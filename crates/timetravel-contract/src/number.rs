//! A whole number of any size, kept exactly (BR1.5, CQ19).
//!
//! The decoder keeps every integer field as the exact number it was written as,
//! so a correctly spelled integer too large for any native type still reaches
//! its limit check instead of being narrowed or overflowing first.

use std::fmt;

/// A whole number: an optional minus sign and ASCII digits, with no leading
/// zeros, and `-0` read as `0`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WholeNumber {
    negative: bool,
    digits: String,
}

impl WholeNumber {
    /// Reads a whole-number token: an optional `-` and one or more ASCII digits.
    /// Leading zeros are dropped. Anything else (a sign `+`, a decimal point, an
    /// exponent, empty text) is `None`.
    #[must_use]
    pub fn parse(token: &str) -> Option<Self> {
        let (negative, digits) = match token.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, token),
        };
        if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let trimmed = digits.trim_start_matches('0');
        if trimmed.is_empty() {
            return Some(Self {
                negative: false,
                digits: "0".to_owned(),
            });
        }
        Some(Self {
            negative,
            digits: trimmed.to_owned(),
        })
    }

    /// Whether the number is below zero.
    #[must_use]
    pub const fn is_negative(&self) -> bool {
        self.negative
    }

    /// The digits of the magnitude, without sign or leading zeros.
    #[must_use]
    pub fn digits(&self) -> &str {
        &self.digits
    }

    /// The value as a `u64`, or `None` when it is negative or too large.
    #[must_use]
    pub fn to_u64(&self) -> Option<u64> {
        if self.negative {
            return None;
        }
        self.digits.parse().ok()
    }

    /// The value as an `i128`, or `None` when it does not fit.
    #[must_use]
    pub fn to_i128(&self) -> Option<i128> {
        self.to_string().parse().ok()
    }
}

impl fmt::Display for WholeNumber {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.negative {
            formatter.write_str("-")?;
        }
        formatter.write_str(&self.digits)
    }
}

impl From<u64> for WholeNumber {
    fn from(value: u64) -> Self {
        Self {
            negative: false,
            digits: value.to_string(),
        }
    }
}

impl From<i64> for WholeNumber {
    fn from(value: i64) -> Self {
        Self {
            negative: value < 0,
            digits: value.unsigned_abs().to_string(),
        }
    }
}
