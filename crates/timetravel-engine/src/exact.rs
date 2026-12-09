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
//! is still answered when every reduced part of the answer fits. [`Num`] is the
//! unbounded intermediate of the 0.3 operations, [`BarLayout`] finds the
//! coordinate of a time with it, and only a required output is judged against
//! the bound.

use std::cmp::Ordering;
use std::fmt;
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
    /// A remainder or another quantity that may not be negative was negative (a
    /// time before the origin is not one: it has a negative whole frame).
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
    /// Splits an exact value into its whole frame (the floor) and its remainder
    /// in `[0, 1)`; a value before the origin has a negative whole frame, so
    /// `-3428 4/7` is frame `-3429` and remainder `3/7`.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] for a remainder that cannot be formed.
    pub fn from_fraction(value: ExactFraction) -> Result<Self, ExactError> {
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

/// A time in frames held as a whole frame (negative before the origin, from
/// contract 0.6) and a remainder in `[0, 1)`, never as one fraction (contract
/// 0.2, decision D4).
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
    /// in `[0, 1)`. The whole frame may be negative; the remainder never is.
    ///
    /// # Errors
    /// [`ExactError::Negative`] for a negative remainder;
    /// [`ExactError::Overflow`] when the carried whole frame is beyond the bound.
    pub fn new(whole: i128, remainder: ExactFraction) -> Result<Self, ExactError> {
        if remainder.numerator < 0 {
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

    /// Splits an exact value into its whole frame (the floor, negative before
    /// the origin) and its remainder in `[0, 1)`.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when the remainder cannot be formed.
    pub fn from_fraction(value: ExactFraction) -> Result<Self, ExactError> {
        if value.numerator >= 0 {
            return Self::new(0, value);
        }
        Ok(Self {
            whole: value.floor(),
            remainder: ExactFraction::new(
                value.numerator.rem_euclid(value.denominator),
                value.denominator,
            )?,
        })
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

// ---------------------------------------------------------------------------
// Contract 0.3: unbounded intermediates, the coordinate of a time, distances
// ---------------------------------------------------------------------------

/// An exact rational with **no bound** on its parts, for the intermediates of
/// `locate`, quantization and `offset` (contract 0.3, decision C1).
///
/// Every operation tries the checked 128-bit path first and, when a step of it
/// overflows (or always, under the `force-wide` harness), repeats the operation
/// on the wide path in `exact_wide.rs`, so no operation here refuses a value
/// for its size; only a division by zero is an error. A value is kept in
/// lowest terms with a positive denominator, and it is held in its 128-bit form
/// whenever it has one, so the common case costs what an [`ExactFraction`] does.
///
/// The bound `2^127 - 1` is applied where a value becomes a **required
/// output**: [`Num::to_fraction`] and [`Num::to_split_time`] refuse a reduced
/// part beyond it with [`ExactError::Overflow`], and nothing else does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Num(Repr);

/// A value's form: always `Small` when it has one, `Wide` only when a reduced
/// part is beyond the bound (so equal values are equal representations).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Repr {
    Small(ExactFraction),
    Wide(wide::Big),
}

impl fmt::Display for Num {
    /// `numerator/denominator`, in lowest terms (a whole number is `n/1`).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Repr::Small(value) => {
                write!(formatter, "{}/{}", value.numerator, value.denominator)
            }
            Repr::Wide(value) => write!(formatter, "{value}"),
        }
    }
}

impl Num {
    /// The value of an [`ExactFraction`].
    #[must_use]
    pub const fn from_fraction(value: ExactFraction) -> Self {
        Self(Repr::Small(value))
    }

    /// The whole number `value`, of any magnitude an `i128` holds (including
    /// `-2^127`, which no [`ExactFraction`] can).
    #[must_use]
    pub fn from_integer(value: i128) -> Self {
        ExactFraction::from_integer(value).map_or_else(
            |_| Self(Repr::Wide(wide::Big::from_integer(value))),
            Self::from_fraction,
        )
    }

    /// The time of a [`SplitTime`], `whole + remainder`, as one exact value.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no time can cause.
    pub fn from_split_time(time: &SplitTime) -> Result<Self, ExactError> {
        Self::from_integer(time.whole()).plus(&Self::from_fraction(time.remainder()))
    }

    fn from_big(value: wide::Big) -> Self {
        value
            .to_small()
            .map_or_else(|| Self(Repr::Wide(value)), Self::from_fraction)
    }

    fn widen(&self) -> wide::Big {
        match &self.0 {
            Repr::Small(value) => wide::Big::from_fraction(*value),
            Repr::Wide(value) => value.clone(),
        }
    }

    /// `self + other`, exactly.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no values can cause.
    pub fn plus(&self, other: &Self) -> Result<Self, ExactError> {
        if !wide::forced()
            && let (Repr::Small(left), Repr::Small(right)) = (&self.0, &other.0)
        {
            match left.add_checked(*right) {
                Ok(sum) => return Ok(Self::from_fraction(sum)),
                Err(ExactError::Overflow) => {}
                Err(fault) => return Err(fault),
            }
        }
        Ok(Self::from_big(self.widen().plus(&other.widen())?))
    }

    /// `-self`.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no value can cause.
    pub fn negated(&self) -> Result<Self, ExactError> {
        match &self.0 {
            Repr::Small(value) => Ok(Self::from_fraction(value.negated()?)),
            Repr::Wide(value) => Ok(Self::from_big(value.negated()?)),
        }
    }

    /// `self - other`, exactly.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no values can cause.
    pub fn minus(&self, other: &Self) -> Result<Self, ExactError> {
        self.plus(&other.negated()?)
    }

    /// `self x other`, exactly.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no values can cause.
    pub fn times(&self, other: &Self) -> Result<Self, ExactError> {
        if !wide::forced()
            && let (Repr::Small(left), Repr::Small(right)) = (&self.0, &other.0)
        {
            match left.mul_checked(*right) {
                Ok(product) => return Ok(Self::from_fraction(product)),
                Err(ExactError::Overflow) => {}
                Err(fault) => return Err(fault),
            }
        }
        Ok(Self::from_big(self.widen().times(&other.widen())?))
    }

    /// `1 / self`.
    fn reciprocal(&self) -> Result<Self, ExactError> {
        match &self.0 {
            Repr::Small(value) => {
                if value.is_zero() {
                    return Err(ExactError::DivisionByZero);
                }
                // Both parts are within the bound, so negating either is exact.
                let (numerator, denominator) = if value.numerator < 0 {
                    (
                        value
                            .denominator
                            .checked_neg()
                            .ok_or(ExactError::Overflow)?,
                        value.numerator.checked_neg().ok_or(ExactError::Overflow)?,
                    )
                } else {
                    (value.denominator, value.numerator)
                };
                Ok(Self::from_fraction(ExactFraction::from_reduced(
                    numerator,
                    denominator,
                )?))
            }
            Repr::Wide(value) => Ok(Self::from_big(value.reciprocal()?)),
        }
    }

    /// `self / other`, exactly.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] when `other` is zero.
    pub fn divided_by(&self, other: &Self) -> Result<Self, ExactError> {
        self.times(&other.reciprocal()?)
    }

    /// The largest whole number not above the value.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no value can cause.
    pub fn floor(&self) -> Result<Self, ExactError> {
        match &self.0 {
            Repr::Small(value) => Ok(Self::from_integer(value.floor())),
            Repr::Wide(value) => Ok(Self::from_big(value.floor()?)),
        }
    }

    /// `|self - other|`, the distance between two values.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no values can cause.
    pub fn distance(&self, other: &Self) -> Result<Self, ExactError> {
        let difference = self.minus(other)?;
        if difference.is_negative() {
            difference.negated()
        } else {
            Ok(difference)
        }
    }

    /// Compares exactly; nothing can overflow.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Ordering {
        match (&self.0, &other.0) {
            (Repr::Small(left), Repr::Small(right)) => left.cmp(right),
            _ => self.widen().compare(&other.widen()),
        }
    }

    /// Whether the value is below zero.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        match &self.0 {
            Repr::Small(value) => value.numerator < 0,
            Repr::Wide(value) => value.is_negative(),
        }
    }

    /// Whether the value is exactly zero.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        matches!(&self.0, Repr::Small(value) if value.is_zero())
    }

    /// The value as an [`ExactFraction`]: a **required output**, so its reduced
    /// numerator and denominator must be within `2^127 - 1`.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when a reduced part is beyond the bound.
    pub const fn to_fraction(&self) -> Result<ExactFraction, ExactError> {
        match &self.0 {
            Repr::Small(value) => Ok(*value),
            Repr::Wide(_) => Err(ExactError::Overflow),
        }
    }

    /// The value as a time, a whole frame and a remainder: a **required
    /// output**, so each reduced part must be within the bound, although the
    /// value as one fraction may not be.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when the whole frame or the remainder is beyond
    /// the bound.
    pub fn to_split_time(&self) -> Result<SplitTime, ExactError> {
        match &self.0 {
            Repr::Small(value) => SplitTime::from_fraction(*value),
            Repr::Wide(value) => {
                let (whole, remainder) = value.split_time()?;
                SplitTime::new(whole, remainder)
            }
        }
    }

    /// The whole number of the value as a `u64`, saturating: 0 for a value below
    /// zero and `u64::MAX` for one above the largest `u64`. A bar number is read
    /// this way, so one beyond any integer is still beyond every limit.
    #[must_use]
    pub fn floor_u64(&self) -> u64 {
        match &self.0 {
            Repr::Small(value) => {
                if value.numerator < 0 {
                    0
                } else {
                    u64::try_from(value.floor()).unwrap_or(u64::MAX)
                }
            }
            Repr::Wide(value) => value.floor_u64(),
        }
    }

    /// The whole number of the value as an `i64`, saturating at both ends: a bar
    /// number is read this way, so one beyond any integer is still beyond every
    /// limit.
    #[must_use]
    pub fn floor_i64(&self) -> i64 {
        match &self.0 {
            Repr::Small(value) => i64::try_from(value.floor()).unwrap_or(if value.numerator < 0 {
                i64::MIN
            } else {
                i64::MAX
            }),
            Repr::Wide(value) => value.floor_i64(),
        }
    }

    /// The smallest whole number not below the value.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no value can cause.
    pub fn ceil(&self) -> Result<Self, ExactError> {
        self.negated()?.floor()?.negated()
    }

    /// The smallest whole number not below the value as an `i64`, saturating at
    /// both ends as [`Num::floor_i64`] does.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no value can cause.
    pub fn ceil_i64(&self) -> Result<i64, ExactError> {
        Ok(self.ceil()?.floor_i64())
    }

    /// The smallest whole number not below the value as a `u64`, saturating as
    /// [`Num::floor_u64`] does: 0 for a value at or below zero and `u64::MAX`
    /// for one above the largest `u64`. A frame or a count of ticks inside a
    /// bounded span is read this way.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no value can cause.
    pub fn ceil_u64(&self) -> Result<u64, ExactError> {
        if self.is_negative() {
            return Ok(0);
        }
        Ok(self.ceil()?.floor_u64())
    }

    /// Both values must be above zero for a greatest common divisor or a least
    /// common multiple.
    fn require_positive(&self, other: &Self) -> Result<(), ExactError> {
        if self.is_negative() || other.is_negative() {
            return Err(ExactError::Negative);
        }
        if self.is_zero() || other.is_zero() {
            return Err(ExactError::DivisionByZero);
        }
        Ok(())
    }

    /// The least common multiple of two positive fractions: the least positive
    /// value that is a whole multiple of both. For `a/b` and `c/d` in lowest
    /// terms it is `lcm(a, c) / gcd(b, d)`, which is again in lowest terms.
    ///
    /// Never refused for its size: a result beyond the 128-bit form is kept
    /// exact on the wide path, and only a required output is judged against the
    /// bound (contract 0.4, `coincidence`).
    ///
    /// # Errors
    /// [`ExactError::Negative`] for a negative value and
    /// [`ExactError::DivisionByZero`] for zero.
    pub fn lcm(&self, other: &Self) -> Result<Self, ExactError> {
        self.require_positive(other)?;
        if !wide::forced()
            && let (Repr::Small(left), Repr::Small(right)) = (&self.0, &other.0)
            && let Some(value) = small_lcm(*left, *right)
        {
            return Ok(Self::from_fraction(value));
        }
        Ok(Self::from_big(self.widen().lcm(&other.widen())?))
    }

    /// The greatest common divisor of two positive fractions: the greatest
    /// positive value of which both are whole multiples, `gcd(a, c) / lcm(b, d)`
    /// for `a/b` and `c/d` in lowest terms.
    ///
    /// # Errors
    /// [`ExactError::Negative`] for a negative value and
    /// [`ExactError::DivisionByZero`] for zero.
    pub fn gcd(&self, other: &Self) -> Result<Self, ExactError> {
        self.require_positive(other)?;
        if !wide::forced()
            && let (Repr::Small(left), Repr::Small(right)) = (&self.0, &other.0)
            && let Some(value) = small_gcd(*left, *right)
        {
            return Ok(Self::from_fraction(value));
        }
        Ok(Self::from_big(self.widen().gcd(&other.widen())?))
    }
}

/// `lcm(left, right)` of two positive fractions on the checked 128-bit path, or
/// `None` when a step of it overflows (the wide path then repeats it).
fn small_lcm(left: ExactFraction, right: ExactFraction) -> Option<ExactFraction> {
    let (a, c) = (
        left.numerator.unsigned_abs(),
        right.numerator.unsigned_abs(),
    );
    let (b, d) = (
        left.denominator.unsigned_abs(),
        right.denominator.unsigned_abs(),
    );
    let numerator = a.checked_div(gcd(a, c))?.checked_mul(c)?;
    ExactFraction::new(
        i128::try_from(numerator).ok()?,
        i128::try_from(gcd(b, d)).ok()?,
    )
    .ok()
}

/// `gcd(left, right)` of two positive fractions on the checked 128-bit path, or
/// `None` when a step of it overflows.
fn small_gcd(left: ExactFraction, right: ExactFraction) -> Option<ExactFraction> {
    let (a, c) = (
        left.numerator.unsigned_abs(),
        right.numerator.unsigned_abs(),
    );
    let (b, d) = (
        left.denominator.unsigned_abs(),
        right.denominator.unsigned_abs(),
    );
    let denominator = b.checked_div(gcd(b, d))?.checked_mul(d)?;
    ExactFraction::new(
        i128::try_from(gcd(a, c)).ok()?,
        i128::try_from(denominator).ok()?,
    )
    .ok()
}

/// The distinct prime factors of `n`, ascending: 12 gives `[2, 3]`, and 0 and 1
/// give none. Trial division, which is cheap for the denominators it serves (a
/// division is at most 1,000,000, so at most 1,000 candidates).
#[must_use]
pub fn distinct_prime_factors(n: u64) -> Vec<u64> {
    let mut primes = Vec::new();
    let mut rest = n;
    let mut candidate: u64 = 2;
    while candidate
        .checked_mul(candidate)
        .is_some_and(|square| square <= rest)
    {
        if rest.checked_rem(candidate) == Some(0) {
            primes.push(candidate);
            while rest.checked_rem(candidate) == Some(0) {
                rest = rest.checked_div(candidate).unwrap_or(1);
            }
        }
        let step = if candidate == 2 { 1 } else { 2 };
        candidate = candidate.saturating_add(step);
    }
    if rest > 1 {
        primes.push(rest);
    }
    primes
}

/// How many whole numbers `p` in `[lo, hi)` have no prime factor in `primes`,
/// as an alternating sum over the squarefree products `e` of the primes
/// (Moebius): the sum of `mu(e) x (floor((hi - 1) / e) - floor((lo - 1) / e))`.
/// For the distinct primes of a denominator `q` it is the number of numerators
/// in the range that are coprime to `q`; `p = 0` counts only when there are no
/// primes (`q = 1`, the fraction `0/1`). An empty or reversed range holds none.
///
/// # Errors
/// [`ExactError::Overflow`] only for more primes than any `u64` has.
pub fn coprime_count_by_primes(primes: &[u64], lo: u64, hi: u64) -> Result<u64, ExactError> {
    if hi <= lo {
        return Ok(0);
    }
    let upper = i128::from(hi).checked_sub(1).ok_or(ExactError::Overflow)?;
    let lower = i128::from(lo).checked_sub(1).ok_or(ExactError::Overflow)?;
    // The squarefree products of the primes, each with its sign (even count of
    // primes: positive).
    let mut products: Vec<(i128, bool)> = vec![(1, true)];
    for prime in primes {
        let prime = i128::from(*prime);
        let mut extended = Vec::with_capacity(products.len().saturating_mul(2));
        for (product, positive) in &products {
            extended.push((
                product.checked_mul(prime).ok_or(ExactError::Overflow)?,
                !positive,
            ));
        }
        products.extend(extended);
    }
    let mut total: i128 = 0;
    for (product, positive) in products {
        let above = upper
            .checked_div_euclid(product)
            .ok_or(ExactError::Overflow)?;
        let below = lower
            .checked_div_euclid(product)
            .ok_or(ExactError::Overflow)?;
        let term = above.checked_sub(below).ok_or(ExactError::Overflow)?;
        total = if positive {
            total.checked_add(term)
        } else {
            total.checked_sub(term)
        }
        .ok_or(ExactError::Overflow)?;
    }
    u64::try_from(total).map_err(|_| ExactError::Overflow)
}

/// How many numerators `p` in `[lo, hi)` are coprime to `denominator`: the
/// number of fractions `p / denominator` in lowest terms in that range of
/// numerators. `coprime_count(q, 0, q)` is Euler's totient of `q`.
///
/// # Errors
/// [`ExactError::DivisionByZero`] for a denominator of 0.
pub fn coprime_count(denominator: u64, lo: u64, hi: u64) -> Result<u64, ExactError> {
    if denominator == 0 {
        return Err(ExactError::DivisionByZero);
    }
    coprime_count_by_primes(&distinct_prime_factors(denominator), lo, hi)
}

/// One beat span of a bar, worked out once: where it starts and ends within the
/// bar and its length, with the reciprocal of the length.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SpanSlot {
    start: Num,
    end: Num,
    length: Num,
    length_reciprocal: Num,
}

/// The coordinate of a time on a timeline: the inverse of `resolve`.
///
/// Built once from the length of a bar and of each beat span (in frames), it
/// finds the bar, span and fraction of any time at or after the origin, and the
/// time of any coordinate, with [`Num`] throughout, so no intermediate is
/// refused for its size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarLayout {
    bar_length: Num,
    bar_reciprocal: Num,
    spans: Vec<SpanSlot>,
}

/// Where a time is: a bar counting from 1 (saturating at both ends of `i64`; bar
/// 0 and below lie before bar 1), a span counting from 0 and the exact fraction
/// of the span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    bar: i64,
    span: usize,
    fraction: Num,
}

impl Location {
    /// A location in a bar, built by the timeline map when it shifts a
    /// segment's own coordinate to the bar number of the whole timeline.
    pub(crate) const fn new(bar: i64, span: usize, fraction: Num) -> Self {
        Self {
            bar,
            span,
            fraction,
        }
    }

    /// The bar, counting from 1 (0 and below before bar 1); `i64::MAX` or
    /// `i64::MIN` for a bar beyond any `i64`.
    #[must_use]
    pub const fn bar(&self) -> i64 {
        self.bar
    }

    /// The beat span within the bar, counting from 0.
    #[must_use]
    pub const fn span(&self) -> usize {
        self.span
    }

    /// The fraction of the span, at least 0 and below 1, exact.
    #[must_use]
    pub const fn fraction(&self) -> &Num {
        &self.fraction
    }
}

impl BarLayout {
    /// A layout for a bar of `bar_length` frames made of spans of the given
    /// lengths, in order.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for no spans, or a bar or a span of zero
    /// length.
    pub fn new(
        bar_length: ExactFraction,
        span_lengths: &[ExactFraction],
    ) -> Result<Self, ExactError> {
        if span_lengths.is_empty() {
            return Err(ExactError::DivisionByZero);
        }
        let one = Num::from_integer(1);
        let bar_length = Num::from_fraction(bar_length);
        let bar_reciprocal = one.divided_by(&bar_length)?;
        let mut start = Num::from_integer(0);
        let mut spans = Vec::with_capacity(span_lengths.len());
        for length in span_lengths {
            let length = Num::from_fraction(*length);
            let end = start.plus(&length)?;
            spans.push(SpanSlot {
                length_reciprocal: one.divided_by(&length)?,
                start: start.clone(),
                end: end.clone(),
                length,
            });
            start = end;
        }
        Ok(Self {
            bar_length,
            bar_reciprocal,
            spans,
        })
    }

    /// How many beat spans a bar has.
    #[must_use]
    pub fn span_count(&self) -> usize {
        self.spans.len()
    }

    /// The length of a bar, in frames.
    #[must_use]
    pub const fn bar_length(&self) -> &Num {
        &self.bar_length
    }

    /// Where span `index` (counting from 0) starts within a bar, in frames, or
    /// `None` for a span the bar does not have.
    #[must_use]
    pub fn span_start(&self, index: usize) -> Option<&Num> {
        self.spans.get(index).map(|slot| &slot.start)
    }

    /// The length of span `index` (counting from 0), in frames, or `None` for a
    /// span the bar does not have.
    #[must_use]
    pub fn span_length(&self, index: usize) -> Option<&Num> {
        self.spans.get(index).map(|slot| &slot.length)
    }

    /// The time, in frames, of a bar (bar 1 is the first; bar 0 and below come
    /// before it, from contract 0.6), a span (from 0) and a fraction of it:
    /// `(bar - 1) x barLength + spanStart + fraction x spanLength`.
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for a span the bar does not have (a
    /// coordinate that names nothing).
    pub fn time_of(&self, bar: i64, span: usize, fraction: &Num) -> Result<Num, ExactError> {
        let slot = self.spans.get(span).ok_or(ExactError::DivisionByZero)?;
        let bars_before = i128::from(bar).saturating_sub(1);
        let bar_start = Num::from_integer(bars_before).times(&self.bar_length)?;
        bar_start
            .plus(&slot.start)?
            .plus(&fraction.times(&slot.length)?)
    }

    /// The coordinate of a time: bar = floor(time / barLength) + 1, the span
    /// whose half-open interval holds the rest, and the fraction of it. A time
    /// on a span boundary belongs to the later span, one on a bar line to the
    /// later bar. A time before the origin is in bar 0 or below.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no time can cause.
    pub fn locate(&self, time: &Num) -> Result<Location, ExactError> {
        let bars = time.times(&self.bar_reciprocal)?.floor()?;
        let offset = time.minus(&bars.times(&self.bar_length)?)?;
        for (index, slot) in self.spans.iter().enumerate() {
            if offset.compare(&slot.end) == Ordering::Less {
                return Ok(Location {
                    bar: bars.floor_i64().saturating_add(1),
                    span: index,
                    fraction: offset.minus(&slot.start)?.times(&slot.length_reciprocal)?,
                });
            }
        }
        // The last span ends where the bar does, so a rest below the bar is
        // always inside one of them.
        Err(ExactError::DivisionByZero)
    }

    /// The span count of a coordinate: `(bar - 1) x spans + span + fraction`,
    /// counting every span as one whatever its length. It is negative before
    /// the origin (bar 0 and below, contract 0.6).
    ///
    /// # Errors
    /// [`ExactError::DivisionByZero`] for a span the bar does not have.
    pub fn span_count_of(&self, bar: i64, span: usize, fraction: &Num) -> Result<Num, ExactError> {
        if span >= self.spans.len() {
            return Err(ExactError::DivisionByZero);
        }
        let bars_before = i128::from(bar).saturating_sub(1);
        let per_bar =
            Num::from_integer(i128::try_from(self.spans.len()).map_err(|_| ExactError::Overflow)?);
        Num::from_integer(bars_before)
            .times(&per_bar)?
            .plus(&Num::from_integer(
                i128::try_from(span).map_err(|_| ExactError::Overflow)?,
            ))?
            .plus(fraction)
    }

    /// The coordinate of a span count: the inverse of [`BarLayout::span_count_of`].
    /// A count below zero is in bar 0 or below.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no count can cause.
    pub fn locate_span_count(&self, count: &Num) -> Result<Location, ExactError> {
        let per_bar =
            Num::from_integer(i128::try_from(self.spans.len()).map_err(|_| ExactError::Overflow)?);
        let bars = count.divided_by(&per_bar)?.floor()?;
        let within = count.minus(&bars.times(&per_bar)?)?;
        let whole = within.floor()?;
        let span = usize::try_from(whole.floor_u64()).map_err(|_| ExactError::Overflow)?;
        Ok(Location {
            bar: bars.floor_i64().saturating_add(1),
            span,
            fraction: within.minus(&whole)?,
        })
    }
}
