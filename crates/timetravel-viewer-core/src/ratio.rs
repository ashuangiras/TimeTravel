//! The viewer's small exact fraction.
//!
//! The viewer does no musical arithmetic (ADR-006): every position, beat length
//! and range length comes from the engine's result as exact decimal text. What
//! the viewer needs is to **subtract the viewport origin exactly** and only then
//! convert to pixels (BR7.7), to halve and double the visible span exactly
//! (BR7.6) and to compare positions. This type does that with checked 128-bit
//! integers (the same width the contract allows) and never wraps: an operation
//! that does not fit returns `None`.
//!
//! A float appears only in [`Ratio::to_f64`], the last edge before a pixel.

use std::cmp::Ordering;
use std::fmt;

/// An exact fraction in lowest terms with a positive denominator.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Ratio {
    num: i128,
    den: i128,
}

fn gcd(a: u128, b: u128) -> u128 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Ratio {
    /// A fraction `numerator / denominator`, reduced. `None` for a zero
    /// denominator or a value that cannot be held.
    #[must_use]
    pub fn new(numerator: i128, denominator: i128) -> Option<Self> {
        if denominator == 0 {
            return None;
        }
        let (mut num, mut den) = (numerator, denominator);
        if den < 0 {
            num = num.checked_neg()?;
            den = den.checked_neg()?;
        }
        let divisor = i128::try_from(gcd(num.unsigned_abs(), den.unsigned_abs())).ok()?;
        // `divisor` is at least 1 because the denominator is not zero.
        Some(Self {
            num: num / divisor,
            den: den / divisor,
        })
    }

    /// A whole number.
    #[must_use]
    pub const fn from_int(value: i128) -> Self {
        Self { num: value, den: 1 }
    }

    /// Reads decimal-text components (an optional `-` and ASCII digits), as the
    /// contract writes them. `None` for anything else, a zero denominator, or
    /// a magnitude beyond 128 bits.
    #[must_use]
    pub fn parse(numerator: &str, denominator: &str) -> Option<Self> {
        Self::new(parse_integer(numerator)?, parse_integer(denominator)?)
    }

    /// The numerator.
    #[must_use]
    pub const fn numer(&self) -> i128 {
        self.num
    }

    /// The denominator, always positive.
    #[must_use]
    pub const fn denom(&self) -> i128 {
        self.den
    }

    /// Whether the value is zero.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.num == 0
    }

    /// The sum, or `None` if it does not fit.
    #[must_use]
    pub fn checked_add(&self, other: &Self) -> Option<Self> {
        let divisor =
            i128::try_from(gcd(self.den.unsigned_abs(), other.den.unsigned_abs())).ok()?;
        let common = (self.den / divisor).checked_mul(other.den)?;
        let left = self.num.checked_mul(common / self.den)?;
        let right = other.num.checked_mul(common / other.den)?;
        Self::new(left.checked_add(right)?, common)
    }

    /// The difference, or `None` if it does not fit.
    #[must_use]
    pub fn checked_sub(&self, other: &Self) -> Option<Self> {
        self.checked_add(&Self {
            num: other.num.checked_neg()?,
            den: other.den,
        })
    }

    /// The product, or `None` if it does not fit.
    #[must_use]
    pub fn checked_mul(&self, other: &Self) -> Option<Self> {
        let cross = |a: i128, b: i128| i128::try_from(gcd(a.unsigned_abs(), b.unsigned_abs())).ok();
        let first = cross(self.num, other.den)?.max(1);
        let second = cross(other.num, self.den)?.max(1);
        let num = (self.num / first).checked_mul(other.num / second)?;
        let den = (self.den / second).checked_mul(other.den / first)?;
        Self::new(num, den)
    }

    /// The quotient, or `None` for a zero divisor or a value that does not fit.
    #[must_use]
    pub fn checked_div(&self, other: &Self) -> Option<Self> {
        if other.num == 0 {
            return None;
        }
        self.checked_mul(&Self::new(other.den, other.num)?)
    }

    /// The largest whole number not above the value.
    #[must_use]
    pub const fn floor(&self) -> i128 {
        self.num.div_euclid(self.den)
    }

    /// The value as a float. Presentation only: the one place a float is made,
    /// after the exact offset has been taken.
    #[must_use]
    pub fn to_f64(&self) -> f64 {
        self.num as f64 / self.den as f64
    }

    /// The value times `scale`, written in decimal with at most `places`
    /// digits after the point, rounded half up (half away from zero when
    /// negative) and with trailing zeros dropped. `None` if it does not fit.
    #[must_use]
    pub fn decimal(&self, places: u32, scale: i128) -> Option<String> {
        let scaled = self.checked_mul(&Self::from_int(scale))?;
        let factor = 10_u128.checked_pow(places)?;
        let magnitude = scaled.num.unsigned_abs().checked_mul(factor)?;
        let den = scaled.den.unsigned_abs();
        let (quotient, remainder) = (magnitude / den, magnitude % den);
        let rounded = if remainder.checked_mul(2)? >= den {
            quotient.checked_add(1)?
        } else {
            quotient
        };
        let (whole, fraction) = (rounded / factor, rounded % factor);
        let sign = if scaled.num < 0 && rounded != 0 {
            "-"
        } else {
            ""
        };
        if fraction == 0 {
            return Some(format!("{sign}{whole}"));
        }
        let digits = format!("{fraction:0width$}", width = places as usize);
        Some(format!("{sign}{whole}.{}", digits.trim_end_matches('0')))
    }
}

fn parse_integer(text: &str) -> Option<i128> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

impl Ord for Ratio {
    /// Compares without cross-multiplying, so no pair of values can overflow:
    /// compare the whole parts, then the fractional parts through their
    /// reciprocals (a continued-fraction walk).
    fn cmp(&self, other: &Self) -> Ordering {
        let (mut a_num, mut a_den, mut b_num, mut b_den) =
            (self.num, self.den, other.num, other.den);
        let mut flipped = false;
        loop {
            let (a_whole, a_rest) = (a_num.div_euclid(a_den), a_num.rem_euclid(a_den));
            let (b_whole, b_rest) = (b_num.div_euclid(b_den), b_num.rem_euclid(b_den));
            let order = if a_whole == b_whole {
                match (a_rest == 0, b_rest == 0) {
                    (true, true) => Ordering::Equal,
                    (true, false) => Ordering::Less,
                    (false, true) => Ordering::Greater,
                    (false, false) => {
                        // x < y exactly when 1/x > 1/y.
                        (a_num, a_den, b_num, b_den) = (a_den, a_rest, b_den, b_rest);
                        flipped = !flipped;
                        continue;
                    }
                }
            } else {
                a_whole.cmp(&b_whole)
            };
            return if flipped { order.reverse() } else { order };
        }
    }
}

impl PartialOrd for Ratio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Ratio {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(formatter, "{}", self.num)
        } else {
            write!(formatter, "{}/{}", self.num, self.den)
        }
    }
}
