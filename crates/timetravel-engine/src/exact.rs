//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! Exact arithmetic (`ExactArithmetic`): fractions of checked 128-bit integers
//! in lowest terms, and frame positions (BR5.1 to BR5.5, NFR1.1 to NFR1.5).
//!
//! No operation here wraps, rounds or panics. The bound [`MAX_MAGNITUDE`]
//! (`2^127 - 1`) applies to the **reduced** result only: an operation reduces
//! common factors before it multiplies, tries the checked 128-bit path first,
//! and when a step of that path overflows repeats the operation on the wide
//! path (`wide`, the only file that names the big-integer crate) and reduces. A
//! reduced numerator or denominator above the bound is an
//! [`ExactError::Overflow`] value; a result that fits is kept even when an
//! intermediate product was larger. The wide form is an internal detail and
//! appears in no public type.
//!
//! [`SplitTime`] holds a time as a whole frame and a remainder for the 0.2
//! operations, so that a time whose single reduced fraction is beyond the bound
//! is still answered when every reduced part of the answer fits.

use std::cmp::Ordering;

// The wide path lives in one private file, `exact_wide.rs`, declared as a child
// of this module so it can reach the private parts of `ExactFraction`; it is the
// only file that names the big-integer crate.
#[path = "exact_wide.rs"]
mod wide;

/// The largest magnitude of a normalized numerator or denominator: `2^127 - 1`.
pub const MAX_MAGNITUDE: i128 = i128::MAX;

/// Whether this build tries the wide path first (the `force-wide` test and
/// measurement harness, never enabled in a shipped build; NFR3.5).
pub const WIDE_FORCED: bool = cfg!(feature = "force-wide");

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

// Scoped allow 1 of 1 in this module: `b` is non-zero inside the loop, so the
// remainder cannot divide by zero, and a `u128` remainder cannot overflow.
#[allow(clippy::arithmetic_side_effects)]
fn gcd(a: u128, b: u128) -> u128 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// `value / divisor` for a divisor that is never zero where it is called.
/// A zero divisor (or `i128::MIN / -1`) is reported, never a panic.
fn quotient(value: i128, divisor: i128) -> Result<i128, ExactError> {
    value.checked_div(divisor).ok_or(ExactError::DivisionByZero)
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
        let (mut numerator, mut denominator) = (
            quotient(numerator, divisor)?,
            quotient(denominator, divisor)?,
        );
        if denominator < 0 {
            // Neither part is `i128::MIN` (refused above), so negating is exact.
            numerator = numerator.checked_neg().ok_or(ExactError::Overflow)?;
            denominator = denominator.checked_neg().ok_or(ExactError::Overflow)?;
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

    fn negated(self) -> Result<Self, ExactError> {
        // The numerator is never `i128::MIN`, so negating it cannot fail.
        Ok(Self {
            numerator: self.numerator.checked_neg().ok_or(ExactError::Overflow)?,
            denominator: self.denominator,
        })
    }

    /// `self + other` on the checked 128-bit path (Knuth, TAOCP 4.5.1: reduce by
    /// the gcd of the denominators first). `Overflow` here means only that this
    /// path could not finish; the caller repeats the step on the wide path.
    fn add_checked(self, other: Self) -> Result<Self, ExactError> {
        let g = gcd_i128(self.denominator, other.denominator);
        let left_scale = quotient(other.denominator, g)?;
        let right_scale = quotient(self.denominator, g)?;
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
            .checked_mul(quotient(other.denominator, g2)?)
            .ok_or(ExactError::Overflow)?;
        Self::from_reduced(quotient(sum, g2)?, denominator)
    }

    /// `self x other` on the checked 128-bit path, cross-reducing first.
    fn mul_checked(self, other: Self) -> Result<Self, ExactError> {
        if self.is_zero() || other.is_zero() {
            return Ok(Self::zero());
        }
        let g1 = gcd_i128(self.numerator, other.denominator);
        let g2 = gcd_i128(other.numerator, self.denominator);
        let numerator = quotient(self.numerator, g1)?
            .checked_mul(quotient(other.numerator, g2)?)
            .ok_or(ExactError::Overflow)?;
        let denominator = quotient(self.denominator, g2)?
            .checked_mul(quotient(other.denominator, g1)?)
            .ok_or(ExactError::Overflow)?;
        Self::from_reduced(numerator, denominator)
    }

    /// `self + other`, exactly.
    ///
    /// Tries the checked 128-bit path; when a step of it overflows, the
    /// operation is repeated on the wide path and reduced, and the bound is
    /// applied to that reduced result (BR5.2, BR5.3).
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when the reduced result is beyond the bound.
    pub fn checked_add(self, other: Self) -> Result<Self, ExactError> {
        if wide::forced() {
            return wide::add(self, other);
        }
        match self.add_checked(other) {
            Err(ExactError::Overflow) => wide::add(self, other),
            outcome => outcome,
        }
    }

    /// `self - other`, exactly.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when the reduced result is beyond the bound.
    pub fn checked_sub(self, other: Self) -> Result<Self, ExactError> {
        self.checked_add(other.negated()?)
    }

    /// `self x other`, exactly. Cross-reduces before multiplying.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when the reduced result is beyond the bound.
    pub fn checked_mul(self, other: Self) -> Result<Self, ExactError> {
        if wide::forced() {
            return wide::mul(self, other);
        }
        match self.mul_checked(other) {
            Err(ExactError::Overflow) => wide::mul(self, other),
            outcome => outcome,
        }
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
                numerator: other
                    .denominator
                    .checked_neg()
                    .ok_or(ExactError::Overflow)?,
                denominator: other.numerator.checked_neg().ok_or(ExactError::Overflow)?,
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
        // remainder / denominator >= 1/2, written so that nothing can overflow:
        // the remainder is below the denominator, so the subtraction is exact.
        let other_side = self
            .denominator
            .checked_sub(remainder)
            .ok_or(ExactError::Overflow)?;
        if remainder >= other_side {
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

/// A non-negative time in frames held as a whole frame and a remainder in
/// `[0, 1)`, never as one fraction (contract 0.2, decision D4).
///
/// The grid forms every time as one reduced fraction, so a time whose reduced
/// numerator is beyond `2^127 - 1` is refused even when its whole frame and its
/// remainder both fit. A `resolve` or `reexpress` point is answered whenever
/// every reduced **output** fits, so its time is built here from parts that are
/// kept apart: the whole frame is added to the whole frame, the two remainders
/// are added with a carry, and a product or a scaling is split into whole frame
/// and remainder at once. Each operation tries the checked 128-bit path first;
/// when a step of it overflows (or always, with the `force-wide` harness) it is
/// repeated on the wide path, which keeps its intermediate unreduced and
/// unnarrowed, and only a reduced result beyond the bound is
/// [`ExactError::Overflow`].
///
/// The grid's own path (`FramePosition::from_fraction`) is not changed, so 0.1
/// answers stay byte-identical.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SplitTime {
    whole: i128,
    remainder: ExactFraction,
}

impl SplitTime {
    /// A time of `whole` frames and `remainder` of a frame. A remainder of 1 or
    /// more is carried into the whole frame, so the stored remainder is always
    /// in `[0, 1)`.
    ///
    /// # Errors
    /// [`ExactError::Negative`] for a negative whole frame or remainder;
    /// [`ExactError::Overflow`] when the carried whole frame is beyond the bound.
    pub fn new(whole: i128, remainder: ExactFraction) -> Result<Self, ExactError> {
        if whole < 0 || remainder.numerator < 0 {
            return Err(ExactError::Negative);
        }
        let carry = remainder.floor();
        if carry == 0 {
            return Ok(Self { whole, remainder });
        }
        let rest = ExactFraction::from_reduced(
            remainder.numerator.rem_euclid(remainder.denominator),
            remainder.denominator,
        )?;
        Ok(Self {
            whole: whole.checked_add(carry).ok_or(ExactError::Overflow)?,
            remainder: rest,
        })
    }

    /// Splits a non-negative exact value into its whole frame and remainder.
    ///
    /// # Errors
    /// [`ExactError::Negative`] for a value before the origin.
    pub fn from_fraction(value: ExactFraction) -> Result<Self, ExactError> {
        Self::new(0, value)
    }

    /// `left x right` for two non-negative values, split into whole frame and
    /// remainder without forming the reduced product, whose numerator may be
    /// beyond the bound while both parts fit.
    ///
    /// # Errors
    /// [`ExactError::Negative`] for a negative input; [`ExactError::Overflow`]
    /// when the whole frame or the reduced remainder is beyond the bound.
    pub fn from_product(left: ExactFraction, right: ExactFraction) -> Result<Self, ExactError> {
        if left.numerator < 0 || right.numerator < 0 {
            return Err(ExactError::Negative);
        }
        if !wide::forced() {
            match left.mul_checked(right) {
                Ok(product) => return Self::from_fraction(product),
                Err(ExactError::Overflow) => {}
                Err(other) => return Err(other),
            }
        }
        let (whole, remainder) = wide::split_product(left, right)?;
        Ok(Self { whole, remainder })
    }

    /// The whole frame, the floor of the time.
    #[must_use]
    pub const fn whole(&self) -> i128 {
        self.whole
    }

    /// The part of a frame after the whole frame, at least 0 and less than 1.
    #[must_use]
    pub const fn remainder(&self) -> ExactFraction {
        self.remainder
    }

    /// `self + other`: the whole frames are added and the remainders are added
    /// with a carry. The sum of the remainders is judged after the carry, so a
    /// sum whose single reduced fraction would be beyond the bound is kept when
    /// the carried result fits.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when the whole frame or the reduced remainder is
    /// beyond the bound.
    pub fn plus(self, other: Self) -> Result<Self, ExactError> {
        let whole = self
            .whole
            .checked_add(other.whole)
            .ok_or(ExactError::Overflow)?;
        let (carry, remainder) = add_remainders(self.remainder, other.remainder)?;
        let whole = if carry {
            whole.checked_add(1).ok_or(ExactError::Overflow)?
        } else {
            whole
        };
        Ok(Self { whole, remainder })
    }

    /// The time divided by `divisor` (a sample rate), as one reduced fraction:
    /// elapsed seconds when the time is in frames at that rate.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for a zero divisor;
    /// [`ExactError::Overflow`] when the reduced result is beyond the bound.
    pub fn seconds(&self, divisor: u64) -> Result<ExactFraction, ExactError> {
        if divisor == 0 {
            return Err(ExactError::DivisionByZero);
        }
        if !wide::forced()
            && let Some(seconds) = self.seconds_checked(divisor)
        {
            return Ok(seconds);
        }
        wide::seconds(self.whole, self.remainder, i128::from(divisor))
    }

    /// `seconds` on the checked path, or `None` when a step of it overflows.
    fn seconds_checked(&self, divisor: u64) -> Option<ExactFraction> {
        let denominator = self.remainder.denominator;
        let numerator = self
            .whole
            .checked_mul(denominator)?
            .checked_add(self.remainder.numerator)?;
        ExactFraction::new(numerator, denominator.checked_mul(i128::from(divisor))?).ok()
    }

    /// The time times `numerator / denominator`, split into whole frame and
    /// remainder: a time in frames at one rate re-expressed at another, with the
    /// target rate as the numerator and the time's own rate as the denominator.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for a zero denominator;
    /// [`ExactError::Overflow`] when the whole frame or the reduced remainder is
    /// beyond the bound.
    pub fn scaled(&self, numerator: u64, denominator: u64) -> Result<Self, ExactError> {
        if denominator == 0 {
            return Err(ExactError::DivisionByZero);
        }
        if !wide::forced()
            && let Some(scaled) = self.scaled_checked(numerator, denominator)
        {
            return Ok(scaled);
        }
        let (whole, remainder) = wide::scaled(
            self.whole,
            self.remainder,
            i128::from(numerator),
            i128::from(denominator),
        )?;
        Ok(Self { whole, remainder })
    }

    /// `scaled` on the checked path, or `None` when a step of it overflows.
    fn scaled_checked(&self, numerator: u64, denominator: u64) -> Option<Self> {
        let time_denominator = self.remainder.denominator;
        let time_numerator = self
            .whole
            .checked_mul(time_denominator)?
            .checked_add(self.remainder.numerator)?
            .checked_mul(i128::from(numerator))?;
        let scaled_denominator = time_denominator.checked_mul(i128::from(denominator))?;
        let rest = time_numerator.rem_euclid(scaled_denominator);
        Some(Self {
            whole: time_numerator.div_euclid(scaled_denominator),
            remainder: ExactFraction::new(rest, scaled_denominator).ok()?,
        })
    }

    /// The time as a frame position, the form the results are written in.
    #[must_use]
    pub const fn position(&self) -> FramePosition {
        FramePosition {
            frame: self.whole,
            remainder: self.remainder,
        }
    }

    /// The frame the time lies on, or the frame before and the frame after.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] if the later frame is beyond the bound.
    pub fn frames(&self) -> Result<Vec<i128>, ExactError> {
        self.position().frames()
    }

    /// The nearest whole frame; an exact half goes to the later frame.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] if the later frame is beyond the bound.
    pub fn nearest_frame(&self) -> Result<i128, ExactError> {
        self.position().nearest_frame()
    }
}

/// `left + right` for two remainders in `[0, 1)`: whether the sum reached 1 and
/// what is left after it. Checked path first, wide path on overflow or when
/// forced.
fn add_remainders(
    left: ExactFraction,
    right: ExactFraction,
) -> Result<(bool, ExactFraction), ExactError> {
    if !wide::forced() {
        match left.add_checked(right) {
            Ok(sum) => return carry_out(sum),
            Err(ExactError::Overflow) => {}
            Err(other) => return Err(other),
        }
    }
    wide::add_remainders(left, right)
}

/// Takes the carry out of a sum of two remainders, which is below 2. The sum is
/// in lowest terms, and so is the sum minus 1 (`gcd(n - d, d) = gcd(n, d)`).
fn carry_out(sum: ExactFraction) -> Result<(bool, ExactFraction), ExactError> {
    if sum.numerator < sum.denominator {
        return Ok((false, sum));
    }
    let rest = sum
        .numerator
        .checked_sub(sum.denominator)
        .ok_or(ExactError::Overflow)?;
    Ok((true, ExactFraction::from_reduced(rest, sum.denominator)?))
}
