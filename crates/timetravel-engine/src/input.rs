//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The shared vocabulary of the engine's input checks (BR1.1 to BR1.6).
//!
//! The engine's blocks (`TimelineDefinition`, `RangeResolver`, `GridGenerator`)
//! each check the fields they own and report a failure in the engine's own
//! terms: which field, and which rule or limit. They know nothing of the wire
//! contract; `EngineApi` is the one place that supplies the documented
//! [`Limits`] and maps a [`Rejection`] to the contract's error (ADR-002).
//!
//! A whole number reaches the engine as a [`WholeInput`]: a decoded integer may
//! be negative or larger than any native type, and that must reach its limit
//! check without wrapping or narrowing, so only its class is kept.

/// A whole number as a caller supplied it, reduced to what the checks need.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WholeInput {
    /// Below zero.
    Negative,
    /// A value of zero or more that fits 64 bits.
    Value(u64),
    /// A correctly spelled whole number above `u64::MAX`, of any size.
    TooLarge,
}

impl From<u64> for WholeInput {
    fn from(value: u64) -> Self {
        Self::Value(value)
    }
}

impl WholeInput {
    /// Whether the value is below 1 (zero or negative). A number above
    /// `u64::MAX` is not.
    #[must_use]
    pub const fn is_below_one(self) -> bool {
        matches!(self, Self::Negative | Self::Value(0))
    }

    /// The value when it is a whole number of 1 or more that fits 64 bits.
    #[must_use]
    pub const fn positive(self) -> Option<u64> {
        match self {
            Self::Value(value) if value >= 1 => Some(value),
            _ => None,
        }
    }

    /// Checks a whole number of 1 or more with a documented maximum: below 1 is
    /// [`Rule::PositiveWholeNumber`] and above `maximum`, of any size, is the
    /// named limit. A value exactly at the maximum is accepted.
    ///
    /// # Errors
    /// A [`Rejection`] naming `field` and the rule or limit.
    pub fn positive_within(
        self,
        field: Field,
        limit: LimitName,
        maximum: u64,
    ) -> Result<u64, Rejection> {
        match self {
            Self::Negative | Self::Value(0) => {
                Err(Rejection::rule(field, Rule::PositiveWholeNumber))
            }
            Self::TooLarge => Err(Rejection::limit(field, limit)),
            Self::Value(value) if value > maximum => Err(Rejection::limit(field, limit)),
            Self::Value(value) => Ok(value),
        }
    }
}

/// The request field a failed check is about. An entry names its place in a
/// list (`BeatGroupingEntry(0)` is `beatGrouping[0]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// `tempo.value`.
    TempoValue,
    /// `meter.numerator`.
    MeterNumerator,
    /// `meter.denominator`.
    MeterDenominator,
    /// `beatGrouping` as a whole.
    BeatGrouping,
    /// One entry of `beatGrouping`.
    BeatGroupingEntry(usize),
    /// `sampleRate`.
    SampleRate,
    /// `startBar`.
    StartBar,
    /// `barCount`.
    BarCount,
    /// `divisions` as a whole.
    Divisions,
    /// One entry of `divisions`.
    DivisionsEntry(usize),
}

/// A rule a value broke (`invalid-field` on the wire).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// The tempo is not digits with an optional decimal point and digits.
    TempoText,
    /// A tempo that contains a slash (contract 0.5) is not two digit strings
    /// separated by one slash.
    TempoRatioText,
    /// The denominator of a ratio tempo is zero (contract 0.5).
    TempoRatioDenominator,
    /// The tempo is zero.
    GreaterThanZero,
    /// The value is not one of the allowed values.
    AllowedValue,
    /// The value is outside the allowed range.
    AllowedRange,
    /// The beat grouping does not add up to the meter numerator.
    GroupingSum,
    /// The value is not a whole number of 1 or more.
    PositiveWholeNumber,
}

/// A documented limit a value went above (`limit-exceeded` on the wire).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitName {
    /// Digits before the decimal point in the tempo text.
    TempoWholeDigits,
    /// Digits after the decimal point in the tempo text.
    TempoDecimalDigits,
    /// Digits before the slash of a ratio tempo (contract 0.5).
    TempoNumeratorDigits,
    /// Digits after the slash of a ratio tempo (contract 0.5).
    TempoDenominatorDigits,
    /// The sample rate.
    SampleRate,
    /// The start bar.
    StartBar,
    /// The bar count.
    BarCount,
    /// One division.
    Division,
    /// The number of divisions supplied.
    DivisionsPerRequest,
}

/// What was wrong with a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// A rule was broken.
    Rule(Rule),
    /// A limit was exceeded.
    Limit(LimitName),
}

/// One failed check: the field and the rule or limit. A block returns the first
/// one it finds and never a partial result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rejection {
    /// The field at fault.
    pub field: Field,
    /// The rule broken or the limit exceeded.
    pub problem: Problem,
}

impl Rejection {
    /// A broken rule on `field`.
    #[must_use]
    pub const fn rule(field: Field, rule: Rule) -> Self {
        Self {
            field,
            problem: Problem::Rule(rule),
        }
    }

    /// An exceeded limit on `field`.
    #[must_use]
    pub const fn limit(field: Field, limit: LimitName) -> Self {
        Self {
            field,
            problem: Problem::Limit(limit),
        }
    }
}

/// The documented input limits, supplied to the checks by `EngineApi` (the
/// engine's blocks hold no limit of their own).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Digits before the decimal point in the tempo text, as supplied.
    pub tempo_whole_digits: usize,
    /// Digits after the decimal point in the tempo text, as supplied.
    pub tempo_decimal_digits: usize,
    /// Digits before the slash of a ratio tempo, as supplied (contract 0.5).
    pub tempo_numerator_digits: usize,
    /// Digits after the slash of a ratio tempo, as supplied (contract 0.5).
    pub tempo_denominator_digits: usize,
    /// The largest sample rate.
    pub sample_rate: u64,
    /// The largest start bar.
    pub start_bar: u64,
    /// The largest bar count.
    pub bar_count: u64,
    /// The largest single division.
    pub division: u64,
    /// The most divisions supplied, counted before duplicates are removed.
    pub divisions_per_request: usize,
}
