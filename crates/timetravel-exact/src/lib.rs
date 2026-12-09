//! Exact rational arithmetic for exact musical time.
//!
//! This crate adds, subtracts, multiplies and divides fractions **exactly**.
//! There are no floating-point numbers anywhere in it, and no operation wraps
//! around, rounds silently or panics. A fraction is always kept in lowest terms
//! with a positive denominator, so equal values are equal fractions.
//!
//! Two kinds of number are provided:
//!
//! - [`ExactFraction`] is a fraction whose numerator and denominator are checked
//!   128-bit integers. It is the type for a **result you keep or hand on**.
//! - [`Num`] is a fraction with no size limit, for the **steps in between**. It
//!   works on the 128-bit form while that is enough and switches by itself to a
//!   wider form when a step needs it, so a long calculation is never refused for
//!   being large half way through. You turn it back into an [`ExactFraction`]
//!   with [`Num::to_fraction`] when you need the answer.
//!
//! # The size bound (applies to results only)
//!
//! [`MAX_MAGNITUDE`] is `2^127 - 1`. It bounds the numerator and the
//! denominator of each **reduced output**: a value that leaves this crate as an
//! [`ExactFraction`]. It is **never** applied to an intermediate. A wide
//! intermediate alone never refuses: `(2^129 - 4) / 8` is answered because the
//! reduced result, `(2^127 - 1) / 2`, fits, even though the number before the
//! division did not.
//!
//! # Two tiers
//!
//! **Stable tier.** This is what a downstream caller should use, and it is
//! everything this page documents: [`MAX_MAGNITUDE`], [`ExactError`],
//! [`ExactFraction`] and [`Num`].
//!
//! **Support tier.** A few more items are public only because the TimeTravel
//! engine, which is another crate, needs them. They are hidden from this
//! documentation on purpose, each one is marked "Support tier" in the source,
//! and **there is no promise about them: they may change in any commit**. Do not
//! use them.
//!
//! # Stability policy
//!
//! 1. The crate is **pre-1.0**. It is meant to be used by path or by git
//!    revision **inside this repository family only**. It is not published to a
//!    registry (`publish = false`) and carries **no semver promise** to third
//!    parties.
//! 2. The stable tier changes only with an **owner-approved entry** in
//!    `docs/api.md`, section "Exact crate changes", together with a migration
//!    note. Its **behaviour** is frozen by this crate's tests and by the
//!    recorded answers of the engine's contract versions 0.1 to 0.7: exactness;
//!    the floor and nearest rules (an exact half goes to the later value); the
//!    `2^127 - 1` bound on **reduced results only**; and "a wide intermediate
//!    alone never refuses".
//! 3. The support tier may change without notice. [`ExactError`] gains a variant
//!    only as a stable-tier change (the enum is not `#[non_exhaustive]`, so a
//!    new variant breaks an exhaustive `match`).
//! 4. The `force-wide` feature is a **test and measurement switch**, not part of
//!    the API: it makes every operation try the wide path first. A shipped build
//!    never enables it.
//! 5. The minimum Rust is 1.93 (`rust-version`), edition 2024, as the rest of
//!    the workspace.
//!
//! # When an operation fails
//!
//! Two different things can make an operation return `Err`. They are described
//! apart, because they have different causes:
//!
//! - an **operation fault**: a division by zero, or a negative operand where the
//!   operation needs a positive one. It does not depend on how big the numbers
//!   are;
//! - the **size bound** above, which applies only when a value becomes an
//!   output.
//!
//! ## [`Num`]: what can fail before `to_fraction`
//!
//! | Operation | Returns | Can it fail before `to_fraction`? | Error and condition |
//! |---|---|---|---|
//! | `from_integer`, `from_fraction`, `compare`, `is_zero`, `is_negative` | a plain value | no | infallible |
//! | `plus`, `minus`, `times`, `negated`, `floor`, `ceil` | `Result` | **no input makes them fail in this version** | The `Result` is kept for the arithmetic's own checked steps. A 128-bit overflow is taken over by the wide form, so there is no size refusal here. Handle the `Result`; an `Ok` says nothing about the bound |
//! | `divided_by` | `Result` | **yes** | [`ExactError::DivisionByZero`] when the divisor is zero (checked first) |
//! | `gcd`, `lcm` | `Result` | **yes** | [`ExactError::Negative`] when either operand is negative (checked first); [`ExactError::DivisionByZero`] when either is zero; never for size |
//! | `to_fraction` | `Result` | this is the size bound itself | [`ExactError::Overflow`] when the reduced numerator or denominator exceeds [`MAX_MAGNITUDE`]. The only size refusal in `Num`'s stable API |
//!
//! ## [`ExactFraction`]: results are outputs, so the bound applies
//!
//! | Operation | Error and condition |
//! |---|---|
//! | `new` | [`ExactError::DivisionByZero`] for a zero denominator; [`ExactError::Overflow`] for a part of magnitude `2^127` (`i128::MIN`) |
//! | `from_integer` | [`ExactError::Overflow`] for `i128::MIN` |
//! | `checked_add`, `checked_sub`, `checked_mul` | [`ExactError::Overflow`] when the **reduced** result is beyond the bound (a wide intermediate alone is not refused) |
//! | `checked_div` | [`ExactError::DivisionByZero`] for a zero divisor; otherwise as above |
//! | `ceil`, `nearest` | [`ExactError::Overflow`] only if the result would leave the `i128` range, which cannot happen for a value inside the bound |
//! | `numerator`, `denominator`, `is_zero`, `is_integer`, `floor` | infallible |
//!
//! ## A refusal can depend on the sequence of numbers
//!
//! Whether a result is refused depends on the numbers combined and on which
//! components are asked for. Example from the engine's tempo maps: with one 4/4
//! bar per segment at 48,000 Hz and one-decimal tempos 100.0, 100.1, ... the
//! start of bar 18 is answered exactly and the start of bar 19 is refused (its
//! elapsed seconds need a numerator above 2^127 - 1), while a map of 256 changes
//! that alternates 100.0 and 100.1 answers bar 257. 256 changes is an input
//! limit; where the refusal begins depends on the tempo sequence, not on the
//! number of changes. Which component is asked for matters too: the sum of those
//! bar lengths taken as one reduced fraction is already refused after 16 terms,
//! earlier than the position, which is answered as a whole frame, a remainder and
//! elapsed seconds, each judged on its own (`tests/failure_conditions.rs` pins
//! both).
//!
//! # A working example
//!
//! This program uses the stable tier only. It checks its own results, so
//! running it as a documentation test proves it still works. The same file is
//! `examples/downstream.rs` (`cargo run -p timetravel-exact --example
//! downstream`) and is what `scripts/verify-exact-example.sh` builds as a
//! standalone package.
//!
//! ```rust
#![doc = include_str!("../examples/downstream.rs")]
//! ```

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::float_arithmetic,
    clippy::float_cmp
)]
// Input-dependent arithmetic is checked (NFR8.2, NFR10.3). Unit tests inside
// `src` are exempt; the integration tests under `tests/` are separate crates and
// are not subject to this attribute.
#![cfg_attr(not(test), deny(clippy::arithmetic_side_effects))]

use std::cmp::Ordering;
use std::fmt;
// The wide path lives in one private file, `wide.rs`, declared as a child of the
// crate root so it can reach the private parts of `ExactFraction`; it is the
// only file that names the big-integer crate.
mod wide;

/// The largest magnitude of a normalized numerator or denominator: `2^127 - 1`.
pub const MAX_MAGNITUDE: i128 = i128::MAX;

/// Support tier: not part of the stable API, no promise, may change in any
/// commit. Public only because the engine, another crate, reads it.
///
/// Whether this build tries the wide path first (the `force-wide` test and
/// measurement harness, never enabled in a shipped build; NFR3.5).
#[doc(hidden)]
pub const WIDE_FORCED: bool = cfg!(feature = "force-wide");

/// Why an exact operation produced no value.
///
/// Which operations return which error is in the failure tables of the crate
/// documentation: a **fault** of the operation (`DivisionByZero`, `Negative`)
/// is a different thing from the size bound (`Overflow`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactError {
    /// A component of the exact result would exceed [`MAX_MAGNITUDE`].
    Overflow,
    /// A fraction with denominator zero, or a division by zero, was requested.
    DivisionByZero,
    /// A quantity that may not be negative was negative. In the stable tier,
    /// `Num::gcd` and `Num::lcm` return it for a negative operand.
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

/// Support tier: not part of the stable API, no promise, may change in any
/// commit. Public only because the engine, another crate, uses it.
///
/// A point in sample frames: a whole-frame address (the floor)
/// plus an exact leftover fraction of one frame in `[0, 1)`.
#[doc(hidden)]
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

/// Support tier: not part of the stable API, no promise, may change in any
/// commit. Public only because the engine, another crate, uses it.
///
/// A time in frames held as a whole frame (negative before the origin, from
/// contract 0.6) and a remainder in `[0, 1)`, never as one fraction (contract
/// 0.2, decision D4).
///
/// The grid forms every time as one reduced fraction, so a time whose reduced
/// numerator is beyond `2^127 - 1` is refused even when its whole frame and its
/// remainder both fit. A point whose time is split this way is answered whenever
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
#[doc(hidden)]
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

    /// The time divided by `divisor` (a rate in frames per second), as one reduced fraction:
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
// Contract 0.3: unbounded intermediates and distances
// ---------------------------------------------------------------------------

/// An exact rational with **no bound** on its parts, for the steps between an
/// input and an output (contract 0.3, decision C1).
///
/// Every operation tries the checked 128-bit path first and, when a step of it
/// overflows (or always, under the `force-wide` harness), repeats the operation
/// on the wide path in `wide.rs`, so no arithmetic operation refuses a value for
/// its size. A value is kept in lowest terms with a positive denominator, and it
/// is held in its 128-bit form whenever it has one, so the common case costs
/// what an [`ExactFraction`] does.
///
/// What can fail before the end is in the failure tables of the crate
/// documentation: `divided_by` for a zero divisor, `gcd` and `lcm` for a
/// negative or zero operand, and nothing else.
///
/// The bound `2^127 - 1` is applied where a value becomes a **required
/// output**: [`Num::to_fraction`] refuses a reduced part beyond it with
/// [`ExactError::Overflow`], and no other stable operation does.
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

    /// Support tier: not part of the stable API, no promise, may change in any
    /// commit.
    ///
    /// The time of a `SplitTime`, `whole + remainder`, as one exact value.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no time can cause.
    #[doc(hidden)]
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
    ///
    /// ```
    /// use timetravel_exact::{ExactError, Num};
    ///
    /// let one = Num::from_integer(1);
    /// let zero = Num::from_integer(0);
    /// assert_eq!(one.divided_by(&zero).err(), Some(ExactError::DivisionByZero));
    /// ```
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

    /// Support tier: not part of the stable API, no promise, may change in any
    /// commit.
    ///
    /// `|self - other|`, the distance between two values.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no values can cause.
    #[doc(hidden)]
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
    ///
    /// ```
    /// use timetravel_exact::{ExactError, Num};
    ///
    /// // 2^128 - 2 is a fine intermediate but is beyond the bound as an output.
    /// let big = Num::from_integer(i128::MAX).times(&Num::from_integer(2))?;
    /// assert_eq!(big.to_fraction().err(), Some(ExactError::Overflow));
    /// // Halved, the reduced result fits again.
    /// let half = big.divided_by(&Num::from_integer(2))?;
    /// assert!(half.to_fraction().is_ok());
    /// # Ok::<(), ExactError>(())
    /// ```
    pub const fn to_fraction(&self) -> Result<ExactFraction, ExactError> {
        match &self.0 {
            Repr::Small(value) => Ok(*value),
            Repr::Wide(_) => Err(ExactError::Overflow),
        }
    }

    /// Support tier: not part of the stable API, no promise, may change in any
    /// commit.
    ///
    /// The value as a time, a whole frame and a remainder: a **required
    /// output**, so each reduced part must be within the bound, although the
    /// value as one fraction may not be.
    ///
    /// # Errors
    /// [`ExactError::Overflow`] when the whole frame or the remainder is beyond
    /// the bound.
    #[doc(hidden)]
    pub fn to_split_time(&self) -> Result<SplitTime, ExactError> {
        match &self.0 {
            Repr::Small(value) => SplitTime::from_fraction(*value),
            Repr::Wide(value) => {
                let (whole, remainder) = value.split_time()?;
                SplitTime::new(whole, remainder)
            }
        }
    }

    /// Support tier: not part of the stable API, no promise, may change in any
    /// commit.
    ///
    /// The whole number of the value as a `u64`, saturating: 0 for a value below
    /// zero and `u64::MAX` for one above the largest `u64`. A count is read
    /// this way, so one beyond any integer is still beyond every limit.
    #[must_use]
    #[doc(hidden)]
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

    /// Support tier: not part of the stable API, no promise, may change in any
    /// commit.
    ///
    /// The whole number of the value as an `i64`, saturating at both ends: a
    /// count is read this way, so one beyond any integer is still beyond every
    /// limit.
    #[must_use]
    #[doc(hidden)]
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

    /// Support tier: not part of the stable API, no promise, may change in any
    /// commit.
    ///
    /// The smallest whole number not below the value as an `i64`, saturating at
    /// both ends as `Num::floor_i64` does.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no value can cause.
    #[doc(hidden)]
    pub fn ceil_i64(&self) -> Result<i64, ExactError> {
        Ok(self.ceil()?.floor_i64())
    }

    /// Support tier: not part of the stable API, no promise, may change in any
    /// commit.
    ///
    /// The smallest whole number not below the value as a `u64`, saturating as
    /// `Num::floor_u64` does: 0 for a value at or below zero and `u64::MAX`
    /// for one above the largest `u64`. A frame or a count inside a
    /// bounded range is read this way.
    ///
    /// # Errors
    /// Only a fault of the arithmetic itself, which no value can cause.
    #[doc(hidden)]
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
