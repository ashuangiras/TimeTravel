//! `EngineApi`: the one entry point that takes a request, typed or decoded, and
//! returns one result or one error through the same semantic validation (BR1.1,
//! BR1.7).
//!
//! For a caller, this module holds the typed request ([`TypedGridRequest`],
//! [`TypedTempo`], [`TypedMeter`]) and the three entry points: [`answer_typed`]
//! for a typed request, [`answer_encoded`] for the bytes of a JSON request and
//! [`answer`] for a request already decoded. They share the semantic
//! validation: the version, each field's value in the fixed order, the derived
//! values and the result size, so the same request gets the same answer from
//! each. The JSON path also runs the decoder's input checks, which a typed
//! request cannot fail: size, an empty input, UTF-8, JSON syntax and nesting,
//! repeated keys, the root object, unknown and missing fields, JSON types, and
//! integer spelling. [`ValidatedRequest`], [`answer_with`] and
//! [`map_exact_error`] are internal test seams, not part of the consumer API.
//!
//! Contract 0.2 adds the entries for the other operations: [`answer_any_encoded`]
//! (the bytes of a request of any operation), [`answer_any`], [`answer_resolve`]
//! and [`answer_reexpress`] (a decoded request), and [`answer_resolve_typed`] and
//! [`answer_reexpress_typed`] with [`TypedResolveRequest`] and
//! [`TypedReexpressRequest`]. They validate in the same fixed order (the timeline
//! fields, then the operation's own fields, then the derived values), and an
//! error found after the version was identified carries that version (decision
//! D2), for the grid too; [`answer_encoded`], [`answer_typed`] and [`answer`]
//! answer the grid as before.
//!
//! It is the only place that knows both the contract's vocabulary and the
//! engine's (ADR-002, BR6.6). Every request, whichever way it arrived, is the
//! contract's exact-integer [`GridRequest`] by the time it is checked:
//!
//! * an **encoded** request has been through the shared decoder (steps 1 to 5
//!   of the contract's check order);
//! * a **typed** Rust request ([`TypedGridRequest`]) has its version checked
//!   first and is then converted, once, into that same form.
//!
//! Then one fixed order runs for both (BR1.1): `tempo.value`, `tempo.note`,
//! `tempo.dotted`, `meter.numerator`, `meter.denominator`, `beatGrouping`,
//! `sampleRate`, `startBar`, `barCount`, `divisions`, `frameRounding`. Each
//! field is checked by the block that owns it (`TimelineDefinition`,
//! `RangeResolver`, `GridGenerator`), with the documented limits supplied from
//! here; `EngineApi` owns only the call order, the two vocabulary words (the
//! counted note and the frame rounding, turned into the engine's enumerations at
//! their own place in the order) and the mapping of each failure to a
//! [`ContractError`]. Only when every field is valid are the derived values
//! computed (an exact result beyond `2^127 - 1` is `unrepresentable-value`) and
//! the result size checked (more than 200,000 positions is `limit-exceeded`
//! before any position is built). The first failure ends the request with one
//! error; no partial result is ever returned.

use timetravel_contract::{
    self as wire, Answer, AnyRequest, ContractError, ContractVersion, CoordinateInput, ExactText,
    FractionInput, GridRequest, GridResult, Meter, ReexpressPoint, ReexpressRequest,
    ReexpressResult, ResolveRequest, ResolveResult, Tempo, WholeNumber, decode_any_request,
    decode_request, limits,
};

use crate::exact::{ExactError, ExactFraction, FramePosition, SplitTime};
use crate::generator::{
    Division, FrameRounding, Grid, GridError, UnavailableSpan, check_divisions, plan as plan_grid,
};
use crate::input::{Field, LimitName, Limits, Problem, Rejection, Rule, WholeInput};
use crate::operations::{
    Coordinate, PointError, PointInput, ReexpressedPoint, Resolved, reexpress_points,
    resolve_points,
};
use crate::range::{
    BarRange, RangeError, check_bar_count, check_start_bar, resolve as resolve_range,
};
use crate::timeline::{
    CountedNote, Timeline, TimelineError, check_beat_grouping, check_meter_denominator,
    check_meter_numerator, check_sample_rate, parse_tempo,
};

// ---------------------------------------------------------------------------
// The typed request
// ---------------------------------------------------------------------------

/// The tempo of a typed request: its exact decimal text, the counted note and
/// whether it carries one dot.
///
/// The tempo counts notes a minute: `120` with [`CountedNote::Quarter`] is 120
/// quarter notes a minute, so one quarter note lasts half a second, 24,000
/// frames at 48 kHz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedTempo {
    /// The tempo text exactly as a caller would write it on the wire (`120`,
    /// `133.3`). It is read exactly and its digits are counted as supplied.
    ///
    /// Allowed: ASCII digits with an optional decimal point followed by digits;
    /// a sign, an exponent, a space, `.5` or `5.` is `invalid-field` with the
    /// rule `tempo-text`. At most 6 digits before the point and 6 after it,
    /// leading and trailing zeros included, or `limit-exceeded`
    /// (`tempo-whole-digits`, `tempo-decimal-digits`). A tempo that reads as
    /// zero is `invalid-field` with the rule `greater-than-zero`. `133.3` is
    /// exactly 1333/10; no floating point is involved.
    pub value: String,
    /// The note the tempo counts.
    pub note: CountedNote,
    /// Whether the counted note has one dot: a dotted quarter is worth three
    /// eighths. The counted note, dotted or not, lasts `60 / tempo` seconds.
    /// It has no default here; on the wire an absent `dotted` is `false`.
    pub dotted: bool,
}

/// The meter of a typed request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedMeter {
    /// Beats in a bar, in notes of the denominator (1 to 32). Anything else is
    /// `invalid-field` with the rule `allowed-range`.
    pub numerator: u64,
    /// The note value of a beat: 1, 2, 4, 8, 16 or 32. Anything else is
    /// `invalid-field` with the rule `allowed-value`.
    pub denominator: u64,
}

/// A request in the Rust caller's form: the tempo as text, whole numbers as
/// bounded unsigned integers, and the counted note and the frame rounding as
/// enumerations that cannot hold an invalid word. It means exactly what the wire
/// request means and is checked by the same code (BR1.7); a value above a limit
/// is `limit-exceeded`, never wrapped or narrowed.
///
/// The version is text so that a caller can name any version: a malformed one
/// (`"99"`) is `invalid-field` with the rule `version-format` and a well-formed
/// unsupported one (`"99.0"`) is `unsupported-version`, before any other field.
///
/// Every field must be given: the type has no `Default`. On the wire two fields
/// may be left out, `dotted` (`false`) and `frameRounding` (off, which is
/// [`FrameRounding::Off`] here). The fields are checked in the contract's fixed
/// order, the first problem ending the request; a typed request is not subject
/// to the encoded-request limits (`request-bytes`, `json-nesting-depth`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedGridRequest {
    /// The contract version the request names (`0.1` is the only one supported).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    ///
    /// Each entry is one beat span (beat group) of every bar, in order:
    /// `[1, 1, 1, 1]` is 4/4 as four quarter-note beats and `[3, 3]` is 6/8 as
    /// two dotted-quarter beats. Each entry is 1 or more (`invalid-field`, rule
    /// `positive-whole-number`, at `beatGrouping[i]`), and the entries add up
    /// to the numerator (rule `grouping-sum`, which an empty list also fails).
    pub beat_grouping: Vec<u64>,
    /// Frames a second (the sample rate in Hz): 1 to 1,000,000. Below 1 is
    /// `invalid-field` (`positive-whole-number`); above is `limit-exceeded`
    /// (`sample-rate`).
    pub sample_rate: u64,
    /// The first bar of the range, counting from bar 1 (the origin): 1 to
    /// 1,000,000 (`positive-whole-number`; limit `start-bar`).
    pub start_bar: u64,
    /// The number of bars: 1 to 10,000 (`positive-whole-number`; limit
    /// `bar-count`).
    pub bar_count: u64,
    /// The divisions, as supplied (duplicates are removed by the generator).
    ///
    /// A division splits every beat span into that many equal parts; 1 is the
    /// beat span itself. At most 64 entries, counted as supplied, before
    /// duplicates are removed (`limit-exceeded`, `divisions-per-request`); each
    /// entry 1 to 1,000,000 (`positive-whole-number` at `divisions[i]`; limit
    /// `division`). An empty list is valid: the result then holds the range and
    /// the ruler, and no positions.
    pub divisions: Vec<u64>,
    /// Whether every position carries the nearest whole frame
    /// ([`FrameRounding::Off`] is the field left out).
    pub frame_rounding: FrameRounding,
}

impl TypedGridRequest {
    /// The one conversion into the internal form: the version is checked first,
    /// then each whole number becomes an exact whole number, the counted note
    /// and the rounding become their wire words and the tempo text is carried
    /// unchanged.
    fn to_request(&self) -> Result<GridRequest, ContractError> {
        let version = typed_version(&self.version)?;
        Ok(GridRequest {
            version,
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            start_bar: WholeNumber::from(self.start_bar),
            bar_count: WholeNumber::from(self.bar_count),
            divisions: wire_numbers(&self.divisions),
            frame_rounding: wire_rounding(self.frame_rounding),
        })
    }
}

/// The version of a typed request: a malformed one is `version-format`, a
/// well-formed one this build does not support is `unsupported-version`. Both
/// are found before any version is identified, so both carry `0.1` (D2).
fn typed_version(text: &str) -> Result<ContractVersion, ContractError> {
    if !wire::is_major_minor(text) {
        return Err(ContractError::version_format(text));
    }
    ContractVersion::parse(text)
        .filter(ContractVersion::is_supported)
        .ok_or_else(|| ContractError::unsupported_version(text))
}

fn wire_tempo(tempo: &TypedTempo) -> Tempo {
    Tempo {
        value: tempo.value.clone(),
        note: note_name(tempo.note).to_owned(),
        dotted: tempo.dotted,
    }
}

fn wire_meter(meter: TypedMeter) -> Meter {
    Meter {
        numerator: WholeNumber::from(meter.numerator),
        denominator: WholeNumber::from(meter.denominator),
    }
}

fn wire_numbers(numbers: &[u64]) -> Vec<WholeNumber> {
    numbers.iter().copied().map(WholeNumber::from).collect()
}

fn wire_rounding(rounding: FrameRounding) -> Option<String> {
    match rounding {
        FrameRounding::Off => None,
        FrameRounding::Nearest => Some("nearest".to_owned()),
    }
}

/// The wire words of the counted note (the contract's vocabulary).
const fn note_name(note: CountedNote) -> &'static str {
    match note {
        CountedNote::Whole => "whole",
        CountedNote::Half => "half",
        CountedNote::Quarter => "quarter",
        CountedNote::Eighth => "eighth",
        CountedNote::Sixteenth => "sixteenth",
        CountedNote::ThirtySecond => "thirty-second",
    }
}

fn note_from_name(name: &str) -> Option<CountedNote> {
    match name {
        "whole" => Some(CountedNote::Whole),
        "half" => Some(CountedNote::Half),
        "quarter" => Some(CountedNote::Quarter),
        "eighth" => Some(CountedNote::Eighth),
        "sixteenth" => Some(CountedNote::Sixteenth),
        "thirty-second" => Some(CountedNote::ThirtySecond),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// The validated request
// ---------------------------------------------------------------------------

/// **Internal**: not part of the consumer API; it may change without notice.
///
/// A request whose every field passed its check, in the engine's own types. It
/// is what the engine step receives (and what a test seam sees, see
/// [`answer_with`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedRequest {
    tempo: ExactFraction,
    note: CountedNote,
    dotted: bool,
    meter_numerator: u32,
    meter_denominator: u32,
    beat_grouping: Vec<u32>,
    sample_rate: u64,
    start_bar: u64,
    bar_count: u64,
    divisions: Vec<Division>,
    rounding: FrameRounding,
}

impl ValidatedRequest {
    /// The first bar of the range.
    #[must_use]
    pub const fn start_bar(&self) -> u64 {
        self.start_bar
    }

    /// The number of bars.
    #[must_use]
    pub const fn bar_count(&self) -> u64 {
        self.bar_count
    }

    /// The divisions as supplied, with any repeats.
    #[must_use]
    pub fn divisions(&self) -> &[Division] {
        &self.divisions
    }

    /// Whether `frameRounding: "nearest"` was requested.
    #[must_use]
    pub const fn nearest_frames(&self) -> bool {
        matches!(self.rounding, FrameRounding::Nearest)
    }
}

/// Answers a typed request: the version is checked first, then the request goes
/// through the same path as a decoded one ([`answer`]). This is the main entry
/// for a Rust caller.
///
/// # Errors
/// One [`ContractError`]: the first problem found, in the order version, then
/// the fields in the contract's fixed order, then the derived values and the
/// result size (BR1.1, BR1.7). Its `code` is one of:
///
/// * `invalid-field`, with the `field` and the `rule` (a malformed version is
///   the rule `version-format`; each field of [`TypedGridRequest`] names its
///   rules);
/// * `unsupported-version`, for a well-formed version this build does not
///   support, listing the supported versions;
/// * `limit-exceeded`, naming the limit: a field above its limit, or a result
///   of more than 200,000 positions (`positions`, with a suggestion);
/// * `unrepresentable-value`, for an exact value beyond `2^127 - 1`, which no
///   request within the documented limits reaches;
/// * `internal-failure` (rule `engine-failure`), only if the engine itself
///   fails.
///
/// A typed request never gets `malformed-request` or the decoder's rules
/// (`required`, `wrong-type`, `unknown-field`, `whole-number`): its types rule
/// them out.
///
/// # Examples
///
/// ```
/// use timetravel_contract::ErrorCode;
/// use timetravel_engine::api::{TypedGridRequest, TypedMeter, TypedTempo, answer_typed};
/// use timetravel_engine::generator::FrameRounding;
/// use timetravel_engine::timeline::CountedNote;
///
/// // The request of `fixtures/raw/invalid-tempo-text-abc.json`, typed.
/// let request = TypedGridRequest {
///     version: "0.1".to_owned(),
///     tempo: TypedTempo {
///         value: "abc".to_owned(),
///         note: CountedNote::Quarter,
///         dotted: false,
///     },
///     meter: TypedMeter {
///         numerator: 4,
///         denominator: 4,
///     },
///     beat_grouping: vec![1, 1, 1, 1],
///     sample_rate: 48_000,
///     start_bar: 1,
///     bar_count: 1,
///     divisions: vec![5, 6],
///     frame_rounding: FrameRounding::Off,
/// };
/// match answer_typed(&request) {
///     Ok(_) => panic!("a tempo of abc is refused"),
///     Err(error) => {
///         assert_eq!(error.code, ErrorCode::InvalidField);
///         assert_eq!(error.code.as_str(), "invalid-field");
///         assert_eq!(error.field.as_deref(), Some("tempo.value"));
///         assert_eq!(error.rule.as_deref(), Some("tempo-text"));
///         assert_eq!(
///             error.message,
///             "Tempo must be written as digits with an optional decimal point and digits, \
///              such as 120 or 133.3."
///         );
///     }
/// }
/// ```
pub fn answer_typed(request: &TypedGridRequest) -> Result<GridResult, ContractError> {
    answer(&request.to_request()?)
}

/// Answers a request in its decoded form: a [`GridRequest`] read by
/// [`decode_request`], or built field by field. The decoder's own checks (size,
/// JSON, unknown fields, field types) have already run or do not apply; the
/// version and every field value are checked here, as for a typed request.
///
/// # Errors
/// One [`ContractError`]: an unsupported version, then the first failing field
/// check in the fixed order, then the derived values and the result size.
pub fn answer(request: &GridRequest) -> Result<GridResult, ContractError> {
    answer_checked(request, |valid| build_result(request, valid))
}

/// Answers an encoded request: the shared decoder, then the same path as
/// [`answer`].
///
/// The input is the bytes of one UTF-8 JSON request, as the command line tool
/// reads it and the bridge receives it, and it gets the same answer as through
/// them. The shared decoder enforces the encoded-request limits here too: more
/// than 1,048,576 bytes is `limit-exceeded` (`request-bytes`), and valid JSON
/// nested more than 64 levels deep is `limit-exceeded` (`json-nesting-depth`).
///
/// # Errors
/// One [`ContractError`]: a decoder error or any error of [`answer`].
///
/// # Examples
///
/// ```
/// use timetravel_contract::encode_result;
/// use timetravel_engine::api::answer_encoded;
///
/// // The request of `fixtures/grid/one-bar-divisions-5-6.json`, as JSON bytes.
/// let request = br#"{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}"#;
/// let Ok(result) = answer_encoded(request) else {
///     panic!("the fixture's request is valid");
/// };
/// assert_eq!(result.range.end_frame_exclusive, "96000");
/// assert_eq!(result.positions[1].time.frame, "4000");
/// assert_eq!(result.positions[2].time.frame, "4800");
///
/// // Encoded, it is the text the command line tool and the bridge write.
/// assert!(encode_result(&result).starts_with(
///     r#"{"kind":"grid-result","version":"0.1","range":{"startBar":1,"barCount":1,"firstFrame":"0","endFrameExclusive":"96000","frameCount":"96000"},"#
/// ));
/// ```
pub fn answer_encoded(input: &[u8]) -> Result<GridResult, ContractError> {
    answer(&decode_request(input)?)
}

/// **Internal**: a test seam, not part of the consumer API; it may change
/// without notice.
///
/// The checks of [`answer`] with the engine step supplied by the caller.
///
/// `build` runs only for a request whose version and fields all passed. This is
/// the test seam for mapping a boundary error from the exact layer to
/// `unrepresentable-value` without a request that could cause it.
///
/// # Errors
/// As [`answer`]; an [`ExactError`] from `build` is mapped by
/// [`map_exact_error`].
pub fn answer_with<F>(request: &GridRequest, build: F) -> Result<GridResult, ContractError>
where
    F: FnOnce(&ValidatedRequest) -> Result<GridResult, ExactError>,
{
    answer_checked(request, |valid| build(valid).map_err(BuildFailure::Exact))
}

/// **Internal**: not part of the consumer API; it may change without notice.
///
/// Maps a failure of the exact layer to the contract's error: a result beyond
/// `2^127 - 1` is `unrepresentable-value` (BR2.5); any other arithmetic fault
/// cannot be caused by a request and is an `internal-failure`.
#[must_use]
pub fn map_exact_error(error: ExactError) -> ContractError {
    match error {
        ExactError::Overflow => ContractError::unrepresentable_value(),
        ExactError::DivisionByZero | ExactError::Negative => ContractError::engine_failure(),
    }
}

/// Why the engine step failed after every field was valid.
#[derive(Debug, Clone, Copy)]
enum BuildFailure {
    Exact(ExactError),
    /// More than 200,000 distinct positions (BR4.9).
    TooManyPositions,
    /// A failure no valid request can cause.
    Fault,
}

impl From<ExactError> for BuildFailure {
    fn from(error: ExactError) -> Self {
        Self::Exact(error)
    }
}

impl From<TimelineError> for BuildFailure {
    fn from(error: TimelineError) -> Self {
        match error {
            TimelineError::Exact(exact) => Self::Exact(exact),
            _ => Self::Fault,
        }
    }
}

impl From<RangeError> for BuildFailure {
    fn from(error: RangeError) -> Self {
        match error {
            RangeError::Exact(exact) => Self::Exact(exact),
            RangeError::ZeroBar => Self::Fault,
        }
    }
}

impl From<GridError> for BuildFailure {
    fn from(error: GridError) -> Self {
        match error {
            GridError::Exact(exact) => Self::Exact(exact),
            GridError::TooManyPositions { .. } => Self::TooManyPositions,
        }
    }
}

fn map_build_failure(failure: BuildFailure) -> ContractError {
    match failure {
        BuildFailure::Exact(error) => map_exact_error(error),
        BuildFailure::TooManyPositions => ContractError::positions_limit(),
        BuildFailure::Fault => ContractError::engine_failure(),
    }
}

/// The one path: version, fields in the fixed order, then the engine step. An
/// error found here carries the request's own version, the one the decoder
/// identified (D2); for `0.1` that changes nothing.
fn answer_checked<F>(request: &GridRequest, build: F) -> Result<GridResult, ContractError>
where
    F: FnOnce(&ValidatedRequest) -> Result<GridResult, BuildFailure>,
{
    if !request.version.is_supported() {
        return Err(ContractError::unsupported_version(request.version.as_str()));
    }
    validate(request)
        .and_then(|valid| build(&valid).map_err(map_build_failure))
        .map_err(|error| error.at_version(&request.version))
}

// ---------------------------------------------------------------------------
// Field validation in the fixed order (BR1.1)
// ---------------------------------------------------------------------------

/// The documented limits, supplied to the blocks that enforce them.
const fn documented_limits() -> Limits {
    Limits {
        tempo_whole_digits: limits::TEMPO_WHOLE_DIGITS,
        tempo_decimal_digits: limits::TEMPO_DECIMAL_DIGITS,
        sample_rate: limits::SAMPLE_RATE,
        start_bar: limits::START_BAR,
        bar_count: limits::BAR_COUNT,
        division: limits::DIVISION,
        divisions_per_request: limits::DIVISIONS_PER_REQUEST,
    }
}

/// A decoded whole number as the checks read it: its class, never narrowed.
fn whole_input(number: &WholeNumber) -> WholeInput {
    if number.is_negative() {
        WholeInput::Negative
    } else {
        number
            .to_u64()
            .map_or(WholeInput::TooLarge, WholeInput::Value)
    }
}

/// Maps a failed check to the contract's error. `numerator` is the meter
/// numerator the beat grouping was checked against.
fn reject(rejection: Rejection, numerator: u32) -> ContractError {
    match (rejection.field, rejection.problem) {
        (Field::TempoValue, Problem::Rule(Rule::TempoText)) => ContractError::tempo_text(),
        (Field::TempoValue, Problem::Rule(Rule::GreaterThanZero)) => {
            ContractError::greater_than_zero()
        }
        (Field::TempoValue, Problem::Limit(LimitName::TempoWholeDigits)) => {
            ContractError::tempo_whole_digits()
        }
        (Field::TempoValue, Problem::Limit(LimitName::TempoDecimalDigits)) => {
            ContractError::tempo_decimal_digits()
        }
        (Field::MeterNumerator, Problem::Rule(Rule::AllowedRange)) => {
            ContractError::allowed_range("meter.numerator")
        }
        (Field::MeterDenominator, Problem::Rule(Rule::AllowedValue)) => {
            ContractError::allowed_value("meter.denominator")
        }
        (Field::BeatGrouping, Problem::Rule(Rule::GroupingSum)) => {
            ContractError::grouping_sum(u64::from(numerator))
        }
        (Field::BeatGroupingEntry(index), Problem::Rule(Rule::PositiveWholeNumber)) => {
            ContractError::positive_whole_number(&format!("beatGrouping[{index}]"))
        }
        (Field::SampleRate, Problem::Rule(Rule::PositiveWholeNumber)) => {
            ContractError::positive_whole_number("sampleRate")
        }
        (Field::SampleRate, Problem::Limit(LimitName::SampleRate)) => {
            ContractError::sample_rate_limit()
        }
        (Field::StartBar, Problem::Rule(Rule::PositiveWholeNumber)) => {
            ContractError::positive_whole_number("startBar")
        }
        (Field::StartBar, Problem::Limit(LimitName::StartBar)) => ContractError::start_bar_limit(),
        (Field::BarCount, Problem::Rule(Rule::PositiveWholeNumber)) => {
            ContractError::positive_whole_number("barCount")
        }
        (Field::BarCount, Problem::Limit(LimitName::BarCount)) => ContractError::bar_count_limit(),
        (Field::Divisions, Problem::Limit(LimitName::DivisionsPerRequest)) => {
            ContractError::divisions_per_request()
        }
        (Field::DivisionsEntry(index), Problem::Rule(Rule::PositiveWholeNumber)) => {
            ContractError::positive_whole_number(&format!("divisions[{index}]"))
        }
        (Field::DivisionsEntry(index), Problem::Limit(LimitName::Division)) => {
            ContractError::division_limit(index)
        }
        // A pairing no check produces: the engine is at fault, not the request.
        _ => ContractError::engine_failure(),
    }
}

fn reject_timeline(error: TimelineError, numerator: u32) -> ContractError {
    match error {
        TimelineError::Rejected(rejection) => reject(rejection, numerator),
        TimelineError::Exact(exact) => map_exact_error(exact),
        _ => ContractError::engine_failure(),
    }
}

/// The fields every operation shares, once each has passed its check: the
/// tempo, the meter, the beat grouping and the sample rate.
struct ValidTimeline {
    tempo: ExactFraction,
    note: CountedNote,
    dotted: bool,
    meter_numerator: u32,
    meter_denominator: u32,
    beat_grouping: Vec<u32>,
    sample_rate: u64,
}

impl ValidTimeline {
    /// The engine's timeline for these fields.
    fn build(&self) -> Result<Timeline, TimelineError> {
        Timeline::new(
            self.tempo,
            self.note,
            self.dotted,
            self.meter_numerator,
            self.meter_denominator,
            &self.beat_grouping,
            self.sample_rate,
        )
    }
}

/// Checks the timeline fields, in the contract's fixed order (BR1.1): the tempo
/// text, the counted note, the meter, the beat grouping and the sample rate.
/// They keep their 0.1 meaning, rules and errors in every operation.
fn validate_timeline(
    tempo: &Tempo,
    meter: &Meter,
    beat_grouping: &[WholeNumber],
    sample_rate: &WholeNumber,
) -> Result<ValidTimeline, ContractError> {
    let limits = documented_limits();
    // tempo.value (BR1.2)
    let tempo_value = parse_tempo(&tempo.value, &limits).map_err(|e| reject_timeline(e, 0))?;
    // tempo.note: the one vocabulary word the engine turns into its own type,
    // here, between the tempo and the meter (BR1.1).
    let note =
        note_from_name(&tempo.note).ok_or_else(|| ContractError::allowed_value("tempo.note"))?;
    // tempo.dotted is a boolean the decoder has already typed.
    let meter_numerator =
        check_meter_numerator(whole_input(&meter.numerator)).map_err(|r| reject(r, 0))?;
    let meter_denominator = check_meter_denominator(whole_input(&meter.denominator))
        .map_err(|r| reject(r, meter_numerator))?;
    let grouping_entries: Vec<WholeInput> = beat_grouping.iter().map(whole_input).collect();
    let beat_grouping = check_beat_grouping(&grouping_entries, meter_numerator)
        .map_err(|r| reject(r, meter_numerator))?;
    let sample_rate = check_sample_rate(whole_input(sample_rate), &limits)
        .map_err(|r| reject(r, meter_numerator))?;
    Ok(ValidTimeline {
        tempo: tempo_value,
        note,
        dotted: tempo.dotted,
        meter_numerator,
        meter_denominator,
        beat_grouping,
        sample_rate,
    })
}

/// Checks the `divisions` field: the count as supplied, then each entry.
fn validate_divisions(
    divisions: &[WholeNumber],
    meter_numerator: u32,
) -> Result<Vec<Division>, ContractError> {
    let limits = documented_limits();
    // Only as many entries are read as can decide the count check, so a very
    // long list is refused without being copied.
    let entries: Vec<WholeInput> = divisions
        .iter()
        .take(limits.divisions_per_request.saturating_add(1))
        .map(whole_input)
        .collect();
    check_divisions(&entries, &limits).map_err(|r| reject(r, meter_numerator))
}

/// Checks the `frameRounding` word, the vocabulary word judged last (BR1.1).
fn validate_rounding(word: Option<&str>) -> Result<FrameRounding, ContractError> {
    match word {
        None => Ok(FrameRounding::Off),
        Some("nearest") => Ok(FrameRounding::Nearest),
        Some(_) => Err(ContractError::allowed_value("frameRounding")),
    }
}

/// Checks every field, in the contract's fixed order, and returns the first
/// problem. Each check belongs to the block that owns the field; this function
/// only orders the calls, supplies the limits and maps the failures.
fn validate(request: &GridRequest) -> Result<ValidatedRequest, ContractError> {
    let limits = documented_limits();
    let timeline = validate_timeline(
        &request.tempo,
        &request.meter,
        &request.beat_grouping,
        &request.sample_rate,
    )?;
    let meter_numerator = timeline.meter_numerator;
    let start_bar = check_start_bar(whole_input(&request.start_bar), &limits)
        .map_err(|r| reject(r, meter_numerator))?;
    let bar_count = check_bar_count(whole_input(&request.bar_count), &limits)
        .map_err(|r| reject(r, meter_numerator))?;
    let divisions = validate_divisions(&request.divisions, meter_numerator)?;
    let rounding = validate_rounding(request.frame_rounding.as_deref())?;
    Ok(ValidatedRequest {
        tempo: timeline.tempo,
        note: timeline.note,
        dotted: timeline.dotted,
        meter_numerator,
        meter_denominator: timeline.meter_denominator,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        start_bar,
        bar_count,
        divisions,
        rounding,
    })
}

// ---------------------------------------------------------------------------
// The engine step: timeline -> range -> plan (size guard) -> grid -> result
// ---------------------------------------------------------------------------

fn build_result(
    request: &GridRequest,
    valid: &ValidatedRequest,
) -> Result<GridResult, BuildFailure> {
    let timeline = Timeline::new(
        valid.tempo,
        valid.note,
        valid.dotted,
        valid.meter_numerator,
        valid.meter_denominator,
        &valid.beat_grouping,
        valid.sample_rate,
    )?;
    let range = resolve_range(&timeline, valid.start_bar, valid.bar_count)?;
    let max_positions = u64::try_from(limits::POSITIONS).unwrap_or(u64::MAX);
    // The size is decided from the patterns alone: a refused request builds no
    // position (BR4.9).
    let planned = plan_grid(&timeline, &range, &valid.divisions, max_positions)?;
    let grid = planned.expand(&timeline, &range, valid.rounding)?;
    Ok(translate(
        request.version.as_str(),
        &range,
        &grid,
        valid.nearest_frames(),
    )?)
}

// ---------------------------------------------------------------------------
// Translation to the contract's result (BR4.6)
// ---------------------------------------------------------------------------

fn fraction_text(value: ExactFraction) -> wire::Fraction {
    wire::Fraction {
        numerator: value.numerator().to_string(),
        denominator: value.denominator().to_string(),
    }
}

fn frame_text(position: &FramePosition) -> wire::FramePosition {
    wire::FramePosition {
        frame: position.frame().to_string(),
        remainder: fraction_text(position.remainder()),
    }
}

fn boundary(position: &FramePosition, nearest: bool) -> Result<wire::BoundaryPoint, ExactError> {
    Ok(wire::BoundaryPoint {
        frame: position.frame().to_string(),
        remainder: fraction_text(position.remainder()),
        nearest_frame: if nearest {
            Some(position.nearest_frame()?.to_string())
        } else {
            None
        },
    })
}

fn bar_text(bar: &crate::range::Bar, nearest: bool) -> Result<wire::Bar, ExactError> {
    let beat_spans = bar
        .beat_spans()
        .iter()
        .map(|span| {
            Ok(wire::BeatSpan {
                span: u64::from(span.span()),
                start: boundary(&span.start(), nearest)?,
                end: boundary(&span.end(), nearest)?,
            })
        })
        .collect::<Result<Vec<wire::BeatSpan>, ExactError>>()?;
    Ok(wire::Bar {
        bar: bar.bar(),
        start: boundary(&bar.start(), nearest)?,
        end: boundary(&bar.end(), nearest)?,
        beat_spans,
    })
}

fn unavailable_text(spans: &[UnavailableSpan]) -> Vec<wire::UnavailableSpan> {
    spans
        .iter()
        .map(|entry| wire::UnavailableSpan {
            division: entry.division(),
            span: u64::from(entry.span()),
            reason: "step-shorter-than-one-frame".to_owned(),
            frames_per_step: fraction_text(entry.frames_per_step()),
        })
        .collect()
}

fn translate(
    version: &str,
    range: &BarRange,
    grid: &Grid,
    nearest: bool,
) -> Result<GridResult, ExactError> {
    let bars = range
        .bars()
        .iter()
        .map(|bar| bar_text(bar, nearest))
        .collect::<Result<Vec<wire::Bar>, ExactError>>()?;
    let positions = grid
        .positions()
        .iter()
        .map(|position| wire::Position {
            coordinate: wire::MusicalCoordinate {
                bar: position.bar(),
                span: u64::from(position.span()),
                fraction: fraction_text(position.fraction()),
            },
            time: frame_text(&position.time()),
            elapsed_seconds: fraction_text(position.elapsed_seconds()),
            frames: position.frames().iter().map(ToString::to_string).collect(),
            nearest_frame: position.nearest_frame().map(|frame| frame.to_string()),
            divisions: position.divisions().to_vec(),
        })
        .collect();
    let unavailable_spans = unavailable_text(grid.unavailable_spans());
    Ok(GridResult {
        version: version.to_owned(),
        range: wire::Range {
            start_bar: range.start_bar(),
            bar_count: range.bar_count(),
            first_frame: range.first_frame().to_string(),
            end_frame_exclusive: range.end_frame_exclusive().to_string(),
            frame_count: range.frame_count().to_string(),
        },
        bars,
        positions,
        unavailable_spans,
    })
}

// ---------------------------------------------------------------------------
// The 0.2 operations: `resolve` and `reexpress` (contract 0.2)
// ---------------------------------------------------------------------------

/// A fraction in a typed 0.2 request, in any terms (`2/14` is `1/7`). Its parts
/// are `u128`, so a value beyond `2^127 - 1` can be written and is refused at its
/// own field path, as on the wire, never wrapped or narrowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedFraction {
    /// The numerator.
    pub numerator: u128,
    /// The denominator: 1 or more, and above the numerator when the fraction
    /// must be below 1.
    pub denominator: u128,
}

/// A musical coordinate in a typed 0.2 request: the bar, the beat span within
/// the bar and a fraction of the span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedCoordinate {
    /// The bar, counting from 1: 1 to 1,010,000 (`positive-whole-number`; limit
    /// `bar-number`).
    pub bar: u64,
    /// The beat span, counting from 1: 1 to the number of `beat_grouping`
    /// entries (`positive-whole-number`; `allowed-range` above).
    pub span: u64,
    /// The fraction of the span: at least 0 and below 1 (`allowed-range`), with a
    /// denominator of 1 or more (`positive-whole-number`).
    pub fraction: TypedFraction,
}

/// A point of a typed `reexpress` request: a coordinate, or a frame position at
/// the request's `sample_rate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypedPoint {
    /// A coordinate, resolved to a time first.
    Coordinate(TypedCoordinate),
    /// `frame + remainder` frames at the request's sample rate. No bar is named,
    /// so none is checked.
    Frame {
        /// The whole frame (`unrepresentable-value` above `2^127 - 1`).
        frame: u128,
        /// The part of a frame after it, below 1; `None` is `0/1`.
        remainder: Option<TypedFraction>,
    },
}

/// A `resolve` request in the Rust caller's form (contract 0.2): the timeline
/// fields of [`TypedGridRequest`], the coordinates to resolve and the optional
/// divisions and rounding. It means exactly what the wire request means and is
/// checked by the same code. The version is text, as for the grid; the operation
/// does not exist in `0.1`, so `"0.1"` is refused with `unknown-field` on
/// `operation`, as a 0.1 request that names one is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedResolveRequest {
    /// The contract version the request names (`0.2`).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
    /// Frames a second: 1 to 1,000,000.
    pub sample_rate: u64,
    /// The coordinates, all of them, in order, with repeats: at most 10,000,
    /// counted as supplied (`limit-exceeded`, `points-per-request`). An empty
    /// list is valid.
    pub points: Vec<TypedCoordinate>,
    /// The divisions that decide each point's `divisions` list, as supplied; an
    /// empty list is valid and gives `[]` for every point.
    pub divisions: Vec<u64>,
    /// Whether every point carries the nearest whole frame.
    pub frame_rounding: FrameRounding,
}

/// A `reexpress` request in the Rust caller's form (contract 0.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedReexpressRequest {
    /// The contract version the request names (`0.2`).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
    /// Frames a second: the rate of every frame-position point.
    pub sample_rate: u64,
    /// The points, all of them, in order, with repeats: at most 10,000. An empty
    /// list is valid.
    pub points: Vec<TypedPoint>,
    /// The target rates: 1 to 8 entries, each 1 to 1,000,000, in order, with
    /// repeats answered again.
    pub sample_rates: Vec<u64>,
    /// Whether every converted time carries the nearest whole frame.
    pub frame_rounding: FrameRounding,
}

fn typed_exact(value: u128) -> Result<ExactText, ContractError> {
    ExactText::parse(&value.to_string()).ok_or_else(ContractError::engine_failure)
}

fn typed_fraction(fraction: TypedFraction) -> Result<FractionInput, ContractError> {
    Ok(FractionInput {
        numerator: typed_exact(fraction.numerator)?,
        denominator: typed_exact(fraction.denominator)?,
    })
}

fn typed_coordinate(coordinate: TypedCoordinate) -> Result<CoordinateInput, ContractError> {
    Ok(CoordinateInput {
        bar: WholeNumber::from(coordinate.bar),
        span: WholeNumber::from(coordinate.span),
        fraction: typed_fraction(coordinate.fraction)?,
    })
}

fn typed_point(point: TypedPoint) -> Result<ReexpressPoint, ContractError> {
    Ok(match point {
        TypedPoint::Coordinate(coordinate) => {
            ReexpressPoint::Coordinate(typed_coordinate(coordinate)?)
        }
        TypedPoint::Frame { frame, remainder } => ReexpressPoint::Frame {
            frame: typed_exact(frame)?,
            remainder: remainder.map(typed_fraction).transpose()?,
        },
    })
}

impl TypedResolveRequest {
    /// The one conversion into the internal form, as for the grid: the version
    /// first, then each part in its wire form.
    fn to_request(&self) -> Result<ResolveRequest, ContractError> {
        Ok(ResolveRequest {
            version: typed_version(&self.version)?,
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            points: self
                .points
                .iter()
                .copied()
                .map(typed_coordinate)
                .collect::<Result<_, _>>()?,
            divisions: wire_numbers(&self.divisions),
            frame_rounding: wire_rounding(self.frame_rounding),
        })
    }
}

impl TypedReexpressRequest {
    /// The one conversion into the internal form.
    fn to_request(&self) -> Result<ReexpressRequest, ContractError> {
        Ok(ReexpressRequest {
            version: typed_version(&self.version)?,
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            points: self
                .points
                .iter()
                .copied()
                .map(typed_point)
                .collect::<Result<_, _>>()?,
            sample_rates: wire_numbers(&self.sample_rates),
            frame_rounding: wire_rounding(self.frame_rounding),
        })
    }
}

/// Answers an encoded request of any operation: the shared decoder with the
/// operation step (`decode_any_request`), then the same path as
/// [`answer_any`]. This is the entry the command line tool and the bridge call.
///
/// A 0.1 request, and a 0.2 request that omits `operation` or names `grid`, is
/// answered as [`answer_encoded`] answers it, with the same text for a 0.1
/// request. A `resolve` or `reexpress` request gets its own result kind.
///
/// # Errors
/// One [`ContractError`]: a decoder error or any error of [`answer_any`]. An
/// error found after the version was identified carries that version (`0.1` or
/// `0.2`); an error found before it carries `0.1`.
///
/// # Examples
///
/// ```
/// use timetravel_contract::{Answer, encode_answer};
/// use timetravel_engine::api::answer_any_encoded;
///
/// // One point: the first beat of bar 3 at 120 quarter-note BPM and 48 kHz.
/// let request = br#"{"version":"0.2","operation":"resolve","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}}]}"#;
/// let Ok(Answer::Resolve(result)) = answer_any_encoded(request) else {
///     panic!("the request is valid");
/// };
/// // Two whole bars of 96,000 frames each come before it: 4 seconds.
/// assert_eq!(result.points[0].time.frame, "192000");
/// assert_eq!(result.points[0].elapsed_seconds.numerator, "4");
/// assert!(encode_answer(&Answer::Resolve(result)).starts_with(r#"{"kind":"resolve-result","version":"0.2""#));
/// ```
pub fn answer_any_encoded(input: &[u8]) -> Result<Answer, ContractError> {
    answer_any(&decode_any_request(input)?)
}

/// Answers a request of any operation in its decoded form (`AnyRequest`, read by
/// [`decode_any_request`]).
///
/// # Errors
/// One [`ContractError`]: the first problem found, in the order version, the
/// timeline fields in their fixed order, the operation's own fields, then the
/// derived values.
pub fn answer_any(request: &AnyRequest) -> Result<Answer, ContractError> {
    match request {
        AnyRequest::Grid(grid) => answer(grid).map(Answer::Grid),
        AnyRequest::Resolve(resolve) => answer_resolve(resolve).map(Answer::Resolve),
        AnyRequest::Reexpress(reexpress) => answer_reexpress(reexpress).map(Answer::Reexpress),
    }
}

/// Answers a typed `resolve` request: the version is checked first, then the
/// request goes through the same path as a decoded one ([`answer_resolve`]).
///
/// # Errors
/// One [`ContractError`], as for [`answer_resolve`]; a malformed version is
/// `version-format` and an unsupported one `unsupported-version`.
///
/// # Examples
///
/// ```
/// use timetravel_engine::api::{
///     TypedCoordinate, TypedFraction, TypedMeter, TypedResolveRequest, TypedTempo,
///     answer_resolve_typed,
/// };
/// use timetravel_engine::generator::FrameRounding;
/// use timetravel_engine::timeline::CountedNote;
///
/// // One seventh of the first beat at 120 quarter-note BPM and 48 kHz: frame
/// // 3,428 and 4/7 of a frame, so between frames 3,428 and 3,429.
/// let request = TypedResolveRequest {
///     version: "0.2".to_owned(),
///     tempo: TypedTempo {
///         value: "120".to_owned(),
///         note: CountedNote::Quarter,
///         dotted: false,
///     },
///     meter: TypedMeter {
///         numerator: 4,
///         denominator: 4,
///     },
///     beat_grouping: vec![1, 1, 1, 1],
///     sample_rate: 48_000,
///     points: vec![TypedCoordinate {
///         bar: 1,
///         span: 1,
///         fraction: TypedFraction {
///             numerator: 1,
///             denominator: 7,
///         },
///     }],
///     divisions: vec![7],
///     frame_rounding: FrameRounding::Nearest,
/// };
/// let Ok(result) = answer_resolve_typed(&request) else {
///     panic!("the request is valid");
/// };
/// let point = &result.points[0];
/// assert_eq!(point.time.frame, "3428");
/// assert_eq!(point.time.remainder.numerator, "4");
/// assert_eq!(point.time.remainder.denominator, "7");
/// assert_eq!(point.frames, ["3428", "3429"]);
/// assert_eq!(point.nearest_frame.as_deref(), Some("3429"));
/// assert_eq!(point.divisions, [7]);
/// ```
pub fn answer_resolve_typed(request: &TypedResolveRequest) -> Result<ResolveResult, ContractError> {
    answer_resolve(&request.to_request()?)
}

/// Answers a typed `reexpress` request: the version is checked first, then the
/// request goes through the same path as a decoded one ([`answer_reexpress`]).
///
/// # Errors
/// One [`ContractError`], as for [`answer_reexpress`].
///
/// # Examples
///
/// ```
/// use timetravel_engine::api::{
///     TypedMeter, TypedPoint, TypedReexpressRequest, TypedTempo, answer_reexpress_typed,
/// };
/// use timetravel_engine::generator::FrameRounding;
/// use timetravel_engine::timeline::CountedNote;
///
/// // 24,000 frames at 48 kHz is half a second: 22,050 frames at 44.1 kHz.
/// let request = TypedReexpressRequest {
///     version: "0.2".to_owned(),
///     tempo: TypedTempo {
///         value: "120".to_owned(),
///         note: CountedNote::Quarter,
///         dotted: false,
///     },
///     meter: TypedMeter {
///         numerator: 4,
///         denominator: 4,
///     },
///     beat_grouping: vec![1, 1, 1, 1],
///     sample_rate: 48_000,
///     points: vec![TypedPoint::Frame {
///         frame: 24_000,
///         remainder: None,
///     }],
///     sample_rates: vec![44_100],
///     frame_rounding: FrameRounding::Off,
/// };
/// let Ok(result) = answer_reexpress_typed(&request) else {
///     panic!("the request is valid");
/// };
/// assert_eq!(result.points[0].elapsed_seconds.denominator, "2");
/// assert_eq!(result.points[0].at_rates[0].time.frame, "22050");
/// ```
pub fn answer_reexpress_typed(
    request: &TypedReexpressRequest,
) -> Result<ReexpressResult, ContractError> {
    answer_reexpress(&request.to_request()?)
}

/// Checks the version of a `resolve` or `reexpress` request, then runs `body`;
/// an error it returns carries the request's version (D2). The operations
/// belong to 0.2: a request built with version 0.1 is refused as a 0.1 request
/// that names one is, with `unknown-field` on `operation`.
fn answer_operation<T>(
    version: &ContractVersion,
    body: impl FnOnce() -> Result<T, ContractError>,
) -> Result<T, ContractError> {
    if !version.is_supported() {
        return Err(ContractError::unsupported_version(version.as_str()));
    }
    if version.is_0_1() {
        return Err(ContractError::unknown_field("operation"));
    }
    body().map_err(|error| error.at_version(version))
}

/// Answers a `resolve` request in its decoded form: the version, the timeline
/// fields in their fixed order, then `points`, `divisions` and `frameRounding`,
/// then the derived values, point by point in request order.
///
/// # Errors
/// One [`ContractError`]: the first problem found. A point's own error names the
/// field (`points[1].span`); a point whose reduced output needs a component
/// above `2^127 - 1` is `unrepresentable-value` with `field` `points[1]`, and
/// nothing is returned for any point (decisions D4 and D5).
pub fn answer_resolve(request: &ResolveRequest) -> Result<ResolveResult, ContractError> {
    answer_operation(&request.version, || {
        let timeline = validate_timeline(
            &request.tempo,
            &request.meter,
            &request.beat_grouping,
            &request.sample_rate,
        )?;
        let points = validate_points(&request.points, timeline.beat_grouping.len())?;
        let divisions = validate_divisions(&request.divisions, timeline.meter_numerator)?;
        let rounding = validate_rounding(request.frame_rounding.as_deref())?;
        let built = timeline
            .build()
            .map_err(|error| map_build_failure(BuildFailure::from(error)))?;
        let resolved =
            resolve_points(&built, &points, &divisions, rounding).map_err(map_point_error)?;
        Ok(resolve_text(request.version.as_str(), &resolved))
    })
}

/// Answers a `reexpress` request in its decoded form: the version, the timeline
/// fields in their fixed order, then `points`, `sampleRates` and
/// `frameRounding`, then the derived values, point by point in request order.
///
/// # Errors
/// One [`ContractError`], as for [`answer_resolve`]; a frame above `2^127 - 1`
/// is `unrepresentable-value` at `points[i].frame`, and an empty `sampleRates` is
/// `allowed-range`.
pub fn answer_reexpress(request: &ReexpressRequest) -> Result<ReexpressResult, ContractError> {
    answer_operation(&request.version, || {
        let timeline = validate_timeline(
            &request.tempo,
            &request.meter,
            &request.beat_grouping,
            &request.sample_rate,
        )?;
        let points = validate_reexpress_points(&request.points, timeline.beat_grouping.len())?;
        let sample_rates = validate_sample_rates(&request.sample_rates)?;
        let rounding = validate_rounding(request.frame_rounding.as_deref())?;
        let built = timeline
            .build()
            .map_err(|error| map_build_failure(BuildFailure::from(error)))?;
        let answered =
            reexpress_points(&built, &points, &sample_rates, rounding).map_err(map_point_error)?;
        Ok(reexpress_text(request.version.as_str(), &answered))
    })
}

/// Maps a failed point to the contract's error: an output beyond `2^127 - 1` is
/// `unrepresentable-value`, naming the point; any other fault cannot be caused
/// by a validated request and is an `internal-failure`.
fn map_point_error(error: PointError) -> ContractError {
    match error {
        PointError::Timeline(exact) => map_exact_error(exact),
        PointError::Point {
            index,
            error: ExactError::Overflow,
        } => ContractError::unrepresentable_at(&format!("points[{index}]")),
        PointError::Point { .. } => ContractError::engine_failure(),
    }
}

/// An exact integer of a request: above `2^127 - 1` is `unrepresentable-value`
/// at its own path (R1), even if the fraction it belongs to would reduce to fit.
fn exact_value(text: &ExactText, path: &str) -> Result<i128, ContractError> {
    if text.exceeds_bound() {
        return Err(ContractError::unrepresentable_at(path));
    }
    text.as_str()
        .parse()
        .map_err(|_| ContractError::engine_failure())
}

/// A fraction (a coordinate's `fraction`, a frame position's `remainder`) at
/// `path`: the numerator and then the denominator are judged against the bound,
/// then a denominator of 0 (`positive-whole-number`), then a value that is not
/// below 1 (`allowed-range`). The result is in lowest terms.
fn validate_fraction(path: &str, fraction: &FractionInput) -> Result<ExactFraction, ContractError> {
    let numerator = exact_value(&fraction.numerator, &format!("{path}.numerator"))?;
    let denominator_path = format!("{path}.denominator");
    let denominator = exact_value(&fraction.denominator, &denominator_path)?;
    if denominator == 0 {
        return Err(ContractError::denominator_positive(&denominator_path));
    }
    if numerator >= denominator {
        return Err(ContractError::fraction_range(path));
    }
    ExactFraction::new(numerator, denominator).map_err(|_| ContractError::engine_failure())
}

/// A coordinate at `path`, its parts in order: the bar, the span (against the
/// number of beat spans in a bar), then the fraction.
fn validate_coordinate(
    path: &str,
    coordinate: &CoordinateInput,
    spans: usize,
) -> Result<Coordinate, ContractError> {
    let bar_path = format!("{path}.bar");
    let bar = whole_input(&coordinate.bar);
    if bar.is_below_one() {
        return Err(ContractError::positive_whole_number(&bar_path));
    }
    let bar = bar
        .positive()
        .filter(|bar| *bar <= limits::BAR_NUMBER)
        .ok_or_else(|| ContractError::bar_number_limit(&bar_path))?;
    let span_path = format!("{path}.span");
    let span = whole_input(&coordinate.span);
    if span.is_below_one() {
        return Err(ContractError::positive_whole_number(&span_path));
    }
    let span = span
        .positive()
        .and_then(|span| usize::try_from(span).ok())
        .filter(|span| *span <= spans)
        .and_then(|span| u32::try_from(span).ok())
        .ok_or_else(|| ContractError::span_range(&span_path, spans))?;
    let fraction = validate_fraction(&format!("{path}.fraction"), &coordinate.fraction)?;
    Ok(Coordinate::new(bar, span, fraction))
}

/// The points of a `resolve` request: the count as supplied, before any entry,
/// then each point in order, whole point by whole point.
fn validate_points(
    points: &[CoordinateInput],
    spans: usize,
) -> Result<Vec<Coordinate>, ContractError> {
    if points.len() > limits::POINTS_PER_REQUEST {
        return Err(ContractError::points_per_request());
    }
    points
        .iter()
        .enumerate()
        .map(|(index, point)| validate_coordinate(&format!("points[{index}]"), point, spans))
        .collect()
}

/// The points of a `reexpress` request: the count first, then each point in
/// order: a coordinate as in `resolve`, or a frame (judged against the bound)
/// and its remainder.
fn validate_reexpress_points(
    points: &[ReexpressPoint],
    spans: usize,
) -> Result<Vec<PointInput>, ContractError> {
    if points.len() > limits::POINTS_PER_REQUEST {
        return Err(ContractError::points_per_request());
    }
    points
        .iter()
        .enumerate()
        .map(|(index, point)| {
            let path = format!("points[{index}]");
            match point {
                ReexpressPoint::Coordinate(coordinate) => {
                    validate_coordinate(&format!("{path}.coordinate"), coordinate, spans)
                        .map(PointInput::Coordinate)
                }
                ReexpressPoint::Frame { frame, remainder } => {
                    let whole = exact_value(frame, &format!("{path}.frame"))?;
                    let remainder = match remainder {
                        Some(fraction) => {
                            validate_fraction(&format!("{path}.remainder"), fraction)?
                        }
                        None => ExactFraction::from_integer(0)
                            .map_err(|_| ContractError::engine_failure())?,
                    };
                    SplitTime::new(whole, remainder)
                        .map(PointInput::Frame)
                        .map_err(|_| ContractError::engine_failure())
                }
            }
        })
        .collect()
}

/// The target rates of a `reexpress` request: an empty list is `allowed-range`,
/// more than 8 is a limit (both before any entry), then each entry in order.
fn validate_sample_rates(rates: &[WholeNumber]) -> Result<Vec<u64>, ContractError> {
    if rates.is_empty() {
        return Err(ContractError::empty_sample_rates());
    }
    if rates.len() > limits::SAMPLE_RATES_PER_REQUEST {
        return Err(ContractError::sample_rates_per_request());
    }
    rates
        .iter()
        .enumerate()
        .map(|(index, rate)| {
            let path = format!("sampleRates[{index}]");
            let rate = whole_input(rate);
            if rate.is_below_one() {
                return Err(ContractError::positive_whole_number(&path));
            }
            rate.positive()
                .filter(|rate| *rate <= limits::SAMPLE_RATE)
                .ok_or_else(|| ContractError::sample_rate_limit_at(&path))
        })
        .collect()
}

fn position_text(
    coordinate: Coordinate,
    time: &FramePosition,
    elapsed_seconds: ExactFraction,
    frames: &[i128],
    nearest_frame: Option<i128>,
    divisions: &[u64],
) -> wire::Position {
    wire::Position {
        coordinate: wire::MusicalCoordinate {
            bar: coordinate.bar(),
            span: u64::from(coordinate.span()),
            fraction: fraction_text(coordinate.fraction()),
        },
        time: frame_text(time),
        elapsed_seconds: fraction_text(elapsed_seconds),
        frames: frames.iter().map(ToString::to_string).collect(),
        nearest_frame: nearest_frame.map(|frame| frame.to_string()),
        divisions: divisions.to_vec(),
    }
}

fn resolve_text(version: &str, resolved: &Resolved) -> ResolveResult {
    ResolveResult {
        version: version.to_owned(),
        points: resolved
            .points()
            .iter()
            .map(|point| {
                position_text(
                    point.coordinate(),
                    &point.time(),
                    point.elapsed_seconds(),
                    point.frames(),
                    point.nearest_frame(),
                    point.divisions(),
                )
            })
            .collect(),
        unavailable_spans: unavailable_text(resolved.unavailable_spans()),
    }
}

fn reexpress_text(version: &str, answered: &[ReexpressedPoint]) -> ReexpressResult {
    ReexpressResult {
        version: version.to_owned(),
        points: answered
            .iter()
            .map(|point| wire::ReexpressedPoint {
                elapsed_seconds: fraction_text(point.elapsed_seconds()),
                at_rates: point
                    .at_rates()
                    .iter()
                    .map(|entry| wire::RateEntry {
                        sample_rate: entry.sample_rate(),
                        time: frame_text(&entry.time()),
                        frames: entry.frames().iter().map(ToString::to_string).collect(),
                        nearest_frame: entry.nearest_frame().map(|frame| frame.to_string()),
                    })
                    .collect(),
            })
            .collect(),
    }
}
