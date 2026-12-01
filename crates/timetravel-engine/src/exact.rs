//! Exact arithmetic (`ExactArithmetic`): fractions of checked 128-bit integers
//! in lowest terms, and frame positions (BR2.3, BR4.1, NFR1.1, NFR1.5).
//!
//! No operation here wraps, rounds or panics. A result whose normalized
//! numerator or denominator would exceed [`MAX_MAGNITUDE`] (`2^127 - 1`) is an
//! [`ExactError::Overflow`] value. Operations reduce before they multiply, so an
//! intermediate product that would overflow while the reduced result fits does
//! not fail. (The one remaining intermediate is the sum inside `checked_add`;
//! U2 tests that wider case before it widens the supported range.)

use std::cmp::Ordering;

/// The largest magnitude of a normalized numerator or denominator: `2^127 - 1`.
pub const MAX_MAGNITUDE: i128 = i128::MAX;

/// Why an exact operation produced no value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactError {
    /// A component of the exact result would exceed [`MAX_MAGNITUDE`].
    Overflow,
    /// A fraction with denominator zero, or a division by zero, was requested.
    DivisionByZero,
    /// A frame position before the origin has no whole-frame address.
    Negative,
}

fn gcd(a: u128, b: u128) -> u128 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The greatest common divisor of two values inside the bound. It never exceeds
/// either value (or the other, when one is zero), so it fits in an `i128`.
fn gcd_i128(a: i128, b: i128) -> i128 {
    i128::try_from(gcd(a.unsigned_abs(), b.unsigned_abs())).unwrap_or(i128::MAX)
}

/// A rational number: numerator over a positive denominator, in lowest terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExactFraction {
    numerator: i128,
    denominator: i128,
}

impl ExactFraction {
    /// Builds `numerator / denominator` in lowest terms.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for a zero denominator;
    /// [`ExactError::Overflow`] when either input has magnitude `2^127`.
    pub fn new(numerator: i128, denominator: i128) -> Result<Self, ExactError> {
        if denominator == 0 {
            return Err(ExactError::DivisionByZero);
        }
        if numerator == i128::MIN || denominator == i128::MIN {
            return Err(ExactError::Overflow);
        }
        if numerator == 0 {
            return Ok(Self::zero());
        }
        let divisor = gcd_i128(numerator, denominator);
        let (mut numerator, mut denominator) = (numerator / divisor, denominator / divisor);
        if denominator < 0 {
            numerator = -numerator;
            denominator = -denominator;
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    /// Builds the whole number `value` as `value / 1`.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when the magnitude is `2^127`.
    pub fn from_integer(value: i128) -> Result<Self, ExactError> {
        Self::new(value, 1)
    }

    const fn zero() -> Self {
        Self {
            numerator: 0,
            denominator: 1,
        }
    }

    /// The numerator (carries the sign).
    #[must_use]
    pub const fn numerator(&self) -> i128 {
        self.numerator
    }

    /// The denominator (always positive).
    #[must_use]
    pub const fn denominator(&self) -> i128 {
        self.denominator
    }

    /// Whether the value is exactly zero.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.numerator == 0
    }

    /// Whether the value is a whole number.
    #[must_use]
    pub const fn is_integer(&self) -> bool {
        self.denominator == 1
    }

    /// Wraps a numerator and denominator already known to be in lowest terms
    /// with a positive denominator, refusing a numerator of magnitude `2^127`.
    fn from_reduced(numerator: i128, denominator: i128) -> Result<Self, ExactError> {
        if numerator == i128::MIN || denominator == i128::MIN {
            return Err(ExactError::Overflow);
        }
        if numerator == 0 {
            return Ok(Self::zero());
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    fn negated(self) -> Self {
        // The numerator is never `i128::MIN`, so negating it cannot overflow.
        Self {
            numerator: -self.numerator,
            denominator: self.denominator,
        }
    }

    /// `self + other`, exactly.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when the reduced result is beyond the bound.
    pub fn checked_add(self, other: Self) -> Result<Self, ExactError> {
        // Knuth, TAOCP 4.5.1: reduce by the gcd of the denominators first.
        let g = gcd_i128(self.denominator, other.denominator);
        let left_scale = other.denominator / g;
        let right_scale = self.denominator / g;
        let sum = self
            .numerator
            .checked_mul(left_scale)
            .zip(other.numerator.checked_mul(right_scale))
            .and_then(|(left, right)| left.checked_add(right))
            .ok_or(ExactError::Overflow)?;
        if sum == 0 {
            return Ok(Self::zero());
        }
        let g2 = gcd_i128(sum, g);
        let denominator = right_scale
            .checked_mul(other.denominator / g2)
            .ok_or(ExactError::Overflow)?;
        Self::from_reduced(sum / g2, denominator)
    }

    /// `self - other`, exactly.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when the reduced result is beyond the bound.
    pub fn checked_sub(self, other: Self) -> Result<Self, ExactError> {
        self.checked_add(other.negated())
    }

    /// `self x other`, exactly. Cross-reduces before multiplying.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when the reduced result is beyond the bound.
    pub fn checked_mul(self, other: Self) -> Result<Self, ExactError> {
        if self.is_zero() || other.is_zero() {
            return Ok(Self::zero());
        }
        let g1 = gcd_i128(self.numerator, other.denominator);
        let g2 = gcd_i128(other.numerator, self.denominator);
        let numerator = (self.numerator / g1)
            .checked_mul(other.numerator / g2)
            .ok_or(ExactError::Overflow)?;
        let denominator = (self.denominator / g2)
            .checked_mul(other.denominator / g1)
            .ok_or(ExactError::Overflow)?;
        Self::from_reduced(numerator, denominator)
    }

    /// `self / other`, exactly.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] when `other` is zero;
    /// [`ExactError::Overflow`] when the reduced result is beyond the bound.
    pub fn checked_div(self, other: Self) -> Result<Self, ExactError> {
        if other.is_zero() {
            return Err(ExactError::DivisionByZero);
        }
        let reciprocal = if other.numerator < 0 {
            Self {
                numerator: -other.denominator,
                denominator: -other.numerator,
            }
        } else {
            Self {
                numerator: other.denominator,
                denominator: other.numerator,
            }
        };
        self.checked_mul(reciprocal)
    }

    /// The largest whole number not above the value.
    #[must_use]
    pub const fn floor(&self) -> i128 {
        self.numerator.div_euclid(self.denominator)
    }

    /// The smallest whole number not below the value.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] if the result would leave the `i128` range
    /// (it cannot for a value inside the bound).
    pub fn ceil(&self) -> Result<i128, ExactError> {
        let floor = self.floor();
        if self.numerator.rem_euclid(self.denominator) == 0 {
            Ok(floor)
        } else {
            floor.checked_add(1).ok_or(ExactError::Overflow)
        }
    }

    /// The nearest whole number; an exact half goes to the later (greater) one.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] if the result would leave the `i128` range
    /// (it cannot for a value inside the bound).
    pub fn nearest(&self) -> Result<i128, ExactError> {
        let floor = self.floor();
        let remainder = self.numerator.rem_euclid(self.denominator);
        // remainder / denominator >= 1/2, written so that nothing can overflow.
        if remainder >= self.denominator - remainder {
            floor.checked_add(1).ok_or(ExactError::Overflow)
        } else {
            Ok(floor)
        }
    }
}

impl PartialOrd for ExactFraction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ExactFraction {
    /// Compares exactly without cross-multiplying, so nothing can overflow: the
    /// whole parts are compared first, then the remainders by comparing their
    /// reciprocals, a Euclid-style loop that ends when a remainder is zero.
    fn cmp(&self, other: &Self) -> Ordering {
        let (mut a, mut b) = (self.numerator, self.denominator);
        let (mut c, mut d) = (other.numerator, other.denominator);
        loop {
            let (whole_left, rest_left) = (a.div_euclid(b), a.rem_euclid(b));
            let (whole_right, rest_right) = (c.div_euclid(d), c.rem_euclid(d));
            if whole_left != whole_right {
                return whole_left.cmp(&whole_right);
            }
            match (rest_left == 0, rest_right == 0) {
                (true, true) => return Ordering::Equal,
                (true, false) => return Ordering::Less,
                (false, true) => return Ordering::Greater,
                (false, false) => {}
            }
            // rest_left/b < rest_right/d  exactly when  d/rest_right < b/rest_left.
            (a, b, c, d) = (d, rest_right, b, rest_left);
        }
    }
}

/// A point on the timeline in sample frames: a whole-frame address (the floor)
/// plus an exact leftover fraction of one frame in `[0, 1)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FramePosition {
    frame: i128,
    remainder: ExactFraction,
}

impl FramePosition {
    /// Splits a non-negative exact value into its whole frame and remainder.
    ///
    /// # Errors
    /// [`ExactError::Negative`] for a value before the origin.
    pub fn from_fraction(value: ExactFraction) -> Result<Self, ExactError> {
        if value.numerator() < 0 {
            return Err(ExactError::Negative);
        }
        let remainder = ExactFraction::new(
            value.numerator().rem_euclid(value.denominator()),
            value.denominator(),
        )?;
        Ok(Self {
            frame: value.floor(),
            remainder,
        })
    }

    /// The whole-frame address (the floor).
    #[must_use]
    pub const fn frame(&self) -> i128 {
        self.frame
    }

    /// The leftover exact fraction of one frame, at least 0 and less than 1.
    #[must_use]
    pub const fn remainder(&self) -> ExactFraction {
        self.remainder
    }

    /// The frame the position lies on, or the frame before and the frame after
    /// when it lies between two frames. A between-frames position is never
    /// replaced by a rounded frame (BR4.1).
    ///
    /// # Errors
    /// [`ExactError::Overflow`] if the later frame would leave the `i128` range
    /// (it cannot for a value inside the bound).
    pub fn frames(&self) -> Result<Vec<i128>, ExactError> {
        if self.remainder.is_zero() {
            Ok(vec![self.frame])
        } else {
            let later = self.frame.checked_add(1).ok_or(ExactError::Overflow)?;
            Ok(vec![self.frame, later])
        }
    }

    /// The nearest whole frame; an exact half goes to the later frame (BR4.4).
    ///
    /// # Errors
    /// [`ExactError::Overflow`] if the later frame would leave the `i128` range
    /// (it cannot for a value inside the bound).
    pub fn nearest_frame(&self) -> Result<i128, ExactError> {
        if self.remainder.nearest()? == 0 {
            Ok(self.frame)
        } else {
            self.frame.checked_add(1).ok_or(ExactError::Overflow)
        }
    }

    /// The position as one exact number of frames, `frame + remainder`.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] if the sum is beyond the bound.
    pub fn to_fraction(&self) -> Result<ExactFraction, ExactError> {
        ExactFraction::from_integer(self.frame)?.checked_add(self.remainder)
    }
}
