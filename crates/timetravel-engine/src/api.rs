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
//! Contract 0.3 adds [`answer_locate`] and [`answer_offset`] (a decoded request),
//! [`answer_locate_typed`] and [`answer_offset_typed`] with
//! [`TypedLocateRequest`] and [`TypedOffsetRequest`], and the dispatcher answers
//! them for a request that names version 0.3. They validate in the same order;
//! the grid entries are unchanged and stay grid-only.
//!
//! Contract 0.4 adds [`answer_window`], [`answer_count`], [`answer_phase`],
//! [`answer_unphase`] and [`answer_coincidence`] (a decoded request) and their
//! typed forms [`answer_window_typed`], [`answer_count_typed`],
//! [`answer_phase_typed`], [`answer_unphase_typed`] and
//! [`answer_coincidence_typed`], with [`TypedWindowRequest`], [`TypedCountRequest`],
//! [`TypedPhaseRequest`], [`TypedUnphaseRequest`] and [`TypedCoincidenceRequest`].
//! The dispatcher answers them for a request that names version 0.4, and they
//! validate in the same order: the timeline fields, the counts, the operation's
//! own fields, then the derived values.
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
    self as wire, Answer, AnyRequest, Assign, CoincidenceRequest, CoincidenceResult, ContractError,
    ContractVersion, CoordinateInput, CountRequest, CountResult, CycleLengthInput, DurationUnit,
    ErrorBody, ExactText, FractionInput, GridRequest, GridResult, InstantInput, LocateRequest,
    LocateResult, Meter, OffsetItem, OffsetRequest, OffsetResult, Operation, PhaseRequest,
    PhaseResult, PositionDomain, PulseCountRequest, PulseCountResult, PulsesRequest, PulsesResult,
    ReexpressPoint, ReexpressRequest, ReexpressResult, ResolveRequest, ResolveResult,
    SignedExactText, SignedFractionInput, Tempo, TimeInput, TimelineChange, UnphaseItem,
    UnphaseRequest, UnphaseResult, WholeNumber, WindowRequest, WindowResult, WindowSpec,
    decode_any_request, decode_request, limits,
};

use crate::coincidence::{Coincidences, class_mix_at, coincidences, unit_mix_at};
use crate::cycle::{
    CycleError, CycleLength, Instant, Phased, UnphaseInput, Unphased, phase_points, unphase_items,
};
use crate::generator::{
    Division, FrameRounding, Grid, GridError, UnavailableSpan, check_divisions,
    grid_unavailable_runs, plan_map as plan_grid,
};
use crate::input::{Field, LimitName, Limits, Problem, Rejection, Rule, WholeInput};
use crate::operations::{
    Coordinate, PointError, PointInput, ReexpressedPoint, Resolved, ResolvedPoint,
    reexpress_points, resolve_points,
};
use crate::pulse::{Pulse, PulseError, lattice};
use crate::range::{
    BarRange, RangeError, check_bar_count, check_start_bar, resolve_map as resolve_range,
};
use crate::timeline::{
    CountedNote, Timeline, TimelineError, TimelineMap, check_beat_grouping,
    check_meter_denominator, check_meter_numerator, check_sample_rate, parse_tempo_forms,
};
use crate::timing::{
    BarBounds, ItemFault, Located, OffsetInput, OffsetUnit, TimingError, locate_times, offset_items,
};
use crate::window::{Assignment, Counted, Window, WindowError, count_ticks, window_positions};
use timetravel_exact::{ExactError, ExactFraction, FramePosition, SplitTime};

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
    /// `133.3`, and from contract version `0.5` a ratio such as `400/3`). It is
    /// read exactly and its digits are counted as supplied.
    ///
    /// Allowed in every version: ASCII digits with an optional decimal point
    /// followed by digits; a sign, an exponent, a space, `.5` or `5.` is
    /// `invalid-field` with the rule `tempo-text`. At most 6 digits before the
    /// point and 6 after it, leading and trailing zeros included, or
    /// `limit-exceeded` (`tempo-whole-digits`, `tempo-decimal-digits`). A tempo
    /// that reads as zero is `invalid-field` with the rule `greater-than-zero`.
    /// `133.3` is exactly 1333/10; no floating point is involved.
    ///
    /// Allowed only when the request's `version` is `"0.5"` or later: a ratio,
    /// exactly two non-empty strings of ASCII digits separated by one slash
    /// (`400/3` is exactly 400/3 counted notes a minute; `800/6` is the same
    /// tempo). No sign, space, decimal point or exponent: `invalid-field`, rule
    /// `tempo-ratio-text`. At most 12 digits before the slash and 7 after it,
    /// leading zeros included, or `limit-exceeded` (`tempo-numerator-digits`,
    /// `tempo-denominator-digits`). A zero denominator is `invalid-field`, rule
    /// `tempo-ratio-denominator`; a zero numerator is `greater-than-zero`. In a
    /// request that names `"0.1"` to `"0.4"` a text with a slash is
    /// `tempo-text`, as it always was.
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

/// One timeline change of a typed request (contract 0.7): a complete definition
/// that takes effect at the start of bar `bar` and holds until the next one. The
/// request's own tempo, meter and beat grouping hold up to the first change.
///
/// It means exactly what an entry of `changes` on the wire means: `bar` is `at.bar`
/// (2 to 1,010,000, greater than the previous change's) and the beat grouping adds
/// up to this change's own meter numerator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedChange {
    /// The bar whose start the change takes effect at.
    pub bar: i64,
    /// The tempo from there on.
    pub tempo: TypedTempo,
    /// The meter from there on.
    pub meter: TypedMeter,
    /// The beat grouping from there on, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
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
    /// The contract version the request names (`0.1` to `0.8` are supported).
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
    /// The timeline changes from contract 0.7 (`changes` on the wire): in
    /// strictly ascending bars, each from bar 2. Leave it empty for no changes.
    /// This field is a Rust source break at 0.7: a caller that builds the
    /// request by struct literal adds `changes: Vec::new()`.
    pub changes: Vec<TypedChange>,
    /// The first bar of the range, counting from bar 1 (the origin): 1 to
    /// 1,000,000 (`positive-whole-number`; limit `start-bar`); from version 0.6
    /// -999 to 1,000,000, bar 0 and below being the bars before bar 1 (limit
    /// `pre-roll-bars`).
    pub start_bar: i64,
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
            changes: wire_changes(&self.changes),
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

fn wire_changes(changes: &[TypedChange]) -> Vec<TimelineChange> {
    changes
        .iter()
        .map(|change| TimelineChange {
            bar: WholeNumber::from(change.bar),
            tempo: wire_tempo(&change.tempo),
            meter: wire_meter(change.meter),
            beat_grouping: wire_numbers(&change.beat_grouping),
        })
        .collect()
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
    changes: Vec<ValidChange>,
    start_bar: i64,
    bar_count: u64,
    divisions: Vec<Division>,
    rounding: FrameRounding,
}

impl ValidatedRequest {
    /// The first bar of the range.
    #[must_use]
    pub const fn start_bar(&self) -> i64 {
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
///     changes: Vec::new(),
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
    /// More than 10,000 unavailable-span entries in one list (contract 0.7).
    UnavailableEntries,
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
        BuildFailure::UnavailableEntries => ContractError::unavailable_entries(),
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
        tempo_numerator_digits: limits::TEMPO_NUMERATOR_DIGITS,
        tempo_denominator_digits: limits::TEMPO_DENOMINATOR_DIGITS,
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
        (Field::TempoValue, Problem::Rule(Rule::TempoRatioText)) => {
            ContractError::tempo_ratio_text()
        }
        (Field::TempoValue, Problem::Rule(Rule::TempoRatioDenominator)) => {
            ContractError::tempo_ratio_denominator()
        }
        (Field::TempoValue, Problem::Rule(Rule::GreaterThanZero)) => {
            ContractError::greater_than_zero()
        }
        (Field::TempoValue, Problem::Limit(LimitName::TempoWholeDigits)) => {
            ContractError::tempo_whole_digits()
        }
        (Field::TempoValue, Problem::Limit(LimitName::TempoDecimalDigits)) => {
            ContractError::tempo_decimal_digits()
        }
        (Field::TempoValue, Problem::Limit(LimitName::TempoNumeratorDigits)) => {
            ContractError::tempo_numerator_digits()
        }
        (Field::TempoValue, Problem::Limit(LimitName::TempoDenominatorDigits)) => {
            ContractError::tempo_denominator_digits()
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
#[derive(Debug, Clone, PartialEq, Eq)]
struct ValidTimeline {
    tempo: ExactFraction,
    note: CountedNote,
    dotted: bool,
    meter_numerator: u32,
    meter_denominator: u32,
    beat_grouping: Vec<u32>,
    sample_rate: u64,
}

/// One entry of `changes` once it passed its checks: the bar it starts at and its
/// definition (carrying the request's one sample rate).
#[derive(Debug, Clone, PartialEq, Eq)]
struct ValidChange {
    bar: i64,
    definition: ValidTimeline,
}

impl ValidTimeline {
    /// The engine's timeline for these fields: one segment's definition.
    fn timeline(&self) -> Result<Timeline, TimelineError> {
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

    /// The engine's timeline map: these fields as the first segment, then each
    /// change as the next one. With no change, one segment.
    fn build_map(&self, changes: &[ValidChange]) -> Result<TimelineMap, BuildFailure> {
        let first = self.timeline()?;
        if changes.is_empty() {
            return Ok(TimelineMap::single(first));
        }
        let later = changes
            .iter()
            .map(|change| Ok((change.bar, change.definition.timeline()?)))
            .collect::<Result<Vec<_>, TimelineError>>()?;
        Ok(TimelineMap::with_changes(first, later)?)
    }

    /// Checks `changes` (after the fields above) and builds the map.
    fn map(
        &self,
        version: &ContractVersion,
        changes: &[TimelineChange],
    ) -> Result<TimelineMap, ContractError> {
        let valid = validate_changes(version, changes, self.sample_rate)?;
        self.build_map(&valid).map_err(map_build_failure)
    }
}

/// The error of the top-level member `error.field` as a member of entry `index`
/// of `changes`: the same error, reported at `changes[index].` and the path.
fn at_change(error: &ContractError, index: usize) -> ContractError {
    let mut body = ErrorBody::clone(error);
    body.field = body.field.map(|field| format!("changes[{index}].{field}"));
    ContractError::from(body)
}

/// The gate of `changes`: a request of a version that does not define it, with a
/// non-empty list, is refused exactly as the decoder refuses the member
/// (`unknown-field`). An empty list is the same request at every version. It is
/// the first value check of every operation, for typed requests (the decoder has
/// already refused a decoded one).
fn gate_changes(
    version: &ContractVersion,
    changes: &[TimelineChange],
    operation: Operation,
) -> Result<(), ContractError> {
    if !version.timeline_changes() && !changes.is_empty() {
        return Err(ContractError::unknown_field_for(operation, "changes"));
    }
    Ok(())
}

/// Checks the bar of entry `index` of `changes`: 2 or more (`allowed-range`), at
/// most 1,010,000 (`bar-number`), then greater than the previous entry's
/// (`change-order`).
fn validate_change_bar(
    number: &WholeNumber,
    index: usize,
    previous: Option<i64>,
) -> Result<i64, ContractError> {
    let path = format!("changes[{index}].at.bar");
    let value = match whole_input(number) {
        WholeInput::Negative | WholeInput::Value(0 | 1) => {
            return Err(ContractError::change_bar_range(&path));
        }
        WholeInput::Value(value) if value <= limits::BAR_NUMBER => i64::try_from(value).ok(),
        WholeInput::Value(_) | WholeInput::TooLarge => None,
    }
    .ok_or_else(|| ContractError::bar_number_limit(&path))?;
    if previous.is_some_and(|previous| value <= previous) {
        return Err(ContractError::change_order(&path));
    }
    Ok(value)
}

/// Checks `changes` as the first problem decides, in the contract's order: the
/// count as supplied, then each entry in turn: its bar, then its tempo, meter and
/// beat grouping with the checks of the top-level members of those names (the
/// beat grouping adds up to the entry's own numerator), reported at the entry's
/// own path. An empty list is valid. The sample rate is the request's.
fn validate_changes(
    version: &ContractVersion,
    changes: &[TimelineChange],
    sample_rate: u64,
) -> Result<Vec<ValidChange>, ContractError> {
    if changes.len() > limits::CHANGES_PER_REQUEST {
        return Err(ContractError::changes_per_request());
    }
    let mut valid: Vec<ValidChange> = Vec::with_capacity(changes.len());
    for (index, change) in changes.iter().enumerate() {
        let bar = validate_change_bar(&change.bar, index, valid.last().map(|last| last.bar))?;
        let definition = validate_definition(
            version,
            &change.tempo,
            &change.meter,
            &change.beat_grouping,
            sample_rate,
        )
        .map_err(|error| at_change(&error, index))?;
        valid.push(ValidChange { bar, definition });
    }
    Ok(valid)
}

/// Checks the timeline fields, in the contract's fixed order (BR1.1): the tempo
/// text, the counted note, the meter, the beat grouping and the sample rate.
/// They keep their 0.1 meaning, rules and errors in every operation. The
/// request's version decides which tempo forms are read (contract 0.5): this is
/// the one place the tempo grammar is gated by version, for decoded and typed
/// requests alike.
fn validate_timeline(
    version: &ContractVersion,
    tempo: &Tempo,
    meter: &Meter,
    beat_grouping: &[WholeNumber],
    sample_rate: &WholeNumber,
) -> Result<ValidTimeline, ContractError> {
    let limits = documented_limits();
    let mut definition = validate_definition(version, tempo, meter, beat_grouping, 1)?;
    definition.sample_rate = check_sample_rate(whole_input(sample_rate), &limits)
        .map_err(|r| reject(r, definition.meter_numerator))?;
    Ok(definition)
}

/// The tempo, the meter and the beat grouping of one definition (the request's
/// own or an entry of `changes`), with `sample_rate` carried unchecked.
fn validate_definition(
    version: &ContractVersion,
    tempo: &Tempo,
    meter: &Meter,
    beat_grouping: &[WholeNumber],
    sample_rate: u64,
) -> Result<ValidTimeline, ContractError> {
    let limits = documented_limits();
    // tempo.value (BR1.2)
    let tempo_value = parse_tempo_forms(&tempo.value, &limits, version.tempo_forms())
        .map_err(|e| reject_timeline(e, 0))?;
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

/// A refused `startBar`: one of the ordinary checks, or (from 0.6) a bar more
/// than 1,000 bars before bar 1.
enum StartBarFault {
    Rejected(Rejection),
    PreRoll,
}

/// Checks `startBar` for the version's position domain: 1 to 1,000,000 before
/// 0.6, -999 to 1,000,000 from it.
fn validate_start_bar(
    version: &ContractVersion,
    number: &WholeNumber,
    limits: &Limits,
) -> Result<i64, StartBarFault> {
    if version.position_domain() == PositionDomain::Signed && number.is_negative() {
        let magnitude = number.digits().parse::<u64>().ok();
        return match magnitude {
            Some(below) if below <= PRE_ROLL_FLOOR_MAGNITUDE => i64::try_from(below)
                .map(i64::wrapping_neg)
                .map_err(|_| StartBarFault::PreRoll),
            _ => Err(StartBarFault::PreRoll),
        };
    }
    let value = if version.position_domain() == PositionDomain::Signed && number.to_u64() == Some(0)
    {
        0
    } else {
        check_start_bar(whole_input(number), limits).map_err(StartBarFault::Rejected)?
    };
    i64::try_from(value).map_err(|_| {
        StartBarFault::Rejected(Rejection::limit(Field::StartBar, LimitName::StartBar))
    })
}

/// Maps a refused `startBar` to the contract's error.
fn reject_bar(fault: StartBarFault, numerator: u32) -> ContractError {
    match fault {
        StartBarFault::Rejected(rejection) => reject(rejection, numerator),
        StartBarFault::PreRoll => ContractError::pre_roll_limit("startBar"),
    }
}

/// The lowest bar a position may be in from 0.6 is -999: 1,000 bars before bar 1
/// counting bar 0 (`limits::PRE_ROLL_BARS` - 1 below zero).
const PRE_ROLL_FLOOR_MAGNITUDE: u64 = limits::PRE_ROLL_BARS - 1;

/// The bars a position may be in for a request's version: bar 1 to 1,010,000
/// before 0.6, bar -999 to 1,010,000 from it.
fn bar_bounds(version: &ContractVersion) -> BarBounds {
    let max = i64::try_from(limits::BAR_NUMBER).unwrap_or(i64::MAX);
    let min = match version.position_domain() {
        PositionDomain::NonNegative => 1,
        PositionDomain::Signed => {
            i64::try_from(PRE_ROLL_FLOOR_MAGNITUDE).map_or(0, i64::wrapping_neg)
        }
    };
    BarBounds::new(min, max)
}

/// A frame or an amount of seconds in a request of a version that reads no
/// position before bar 1: a sign is `decimal-text` at its own path, as the decoder
/// reports it. A decoded request below 0.6 never reaches this with a sign (the
/// decoder refused it); a typed one is judged here, first among the value
/// checks, which is where the decoder judges it.
fn gate_frame(
    domain: PositionDomain,
    frame: &SignedExactText,
    path: &str,
) -> Result<(), ContractError> {
    if domain == PositionDomain::NonNegative && frame.is_negative() {
        return Err(ContractError::decimal_text(path));
    }
    Ok(())
}

fn gate_seconds(
    domain: PositionDomain,
    seconds: &SignedFractionInput,
    path: &str,
) -> Result<(), ContractError> {
    gate_frame(domain, &seconds.numerator, &format!("{path}.numerator"))
}

fn gate_instant(
    domain: PositionDomain,
    instant: &InstantInput,
    path: &str,
) -> Result<(), ContractError> {
    match instant {
        InstantInput::Coordinate(_) => Ok(()),
        InstantInput::Frame { frame, .. } => gate_frame(domain, frame, &format!("{path}.frame")),
        InstantInput::Seconds(seconds) => gate_seconds(domain, seconds, &format!("{path}.seconds")),
    }
}

fn gate_window(domain: PositionDomain, window: &WindowSpec) -> Result<(), ContractError> {
    gate_frame(domain, &window.first_frame, "window.firstFrame")?;
    gate_frame(
        domain,
        &window.end_frame_exclusive,
        "window.endFrameExclusive",
    )
}

/// Checks every field, in the contract's fixed order, and returns the first
/// problem. Each check belongs to the block that owns the field; this function
/// only orders the calls, supplies the limits and maps the failures.
fn validate(request: &GridRequest) -> Result<ValidatedRequest, ContractError> {
    let limits = documented_limits();
    gate_changes(&request.version, &request.changes, Operation::Grid)?;
    let timeline = validate_timeline(
        &request.version,
        &request.tempo,
        &request.meter,
        &request.beat_grouping,
        &request.sample_rate,
    )?;
    let changes = validate_changes(&request.version, &request.changes, timeline.sample_rate)?;
    let meter_numerator = timeline.meter_numerator;
    let start_bar = validate_start_bar(&request.version, &request.start_bar, &limits)
        .map_err(|r| reject_bar(r, meter_numerator))?;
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
        changes,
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
    let first = ValidTimeline {
        tempo: valid.tempo,
        note: valid.note,
        dotted: valid.dotted,
        meter_numerator: valid.meter_numerator,
        meter_denominator: valid.meter_denominator,
        beat_grouping: valid.beat_grouping.clone(),
        sample_rate: valid.sample_rate,
    };
    let map = first.build_map(&valid.changes)?;
    let range = resolve_range(&map, valid.start_bar, valid.bar_count)?;
    let max_positions = u64::try_from(limits::POSITIONS).unwrap_or(u64::MAX);
    // The size is decided from the patterns alone: a refused request builds no
    // position (BR4.9).
    let planned = plan_grid(&map, &range, &valid.divisions, max_positions)?;
    let mut grid = planned.expand_map(&map, &range, valid.rounding)?;
    if map.has_changes() {
        // The last refusal: after validation and the positions limit.
        let runs = grid_unavailable_runs(&map, &range, &valid.divisions)?
            .ok_or(BuildFailure::UnavailableEntries)?;
        grid = grid.with_unavailable_spans(runs);
    }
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
            first_bar: entry.first_bar(),
            last_bar: entry.last_bar(),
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
    /// `bar-number`); from version 0.6 -999 to 1,010,000, bar 0 and below being the
    /// bars before bar 1 (limit `pre-roll-bars`).
    pub bar: i64,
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
        /// The whole frame (`unrepresentable-value` above `2^127 - 1` in
        /// magnitude); negative only from version 0.6 (`decimal-text` before).
        frame: i128,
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
    /// The timeline changes (contract 0.7); empty for none.
    pub changes: Vec<TypedChange>,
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
    /// The timeline changes (contract 0.7); empty for none.
    pub changes: Vec<TypedChange>,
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

/// A signed whole frame in its wire form. Whether a sign is allowed is judged
/// with the other value checks of the version (`gate_frame`), as the decoder
/// judges it, so a typed request below 0.6 gets the decoded request's error.
fn typed_frame(value: i128) -> Result<SignedExactText, ContractError> {
    SignedExactText::parse(&value.to_string()).ok_or_else(ContractError::engine_failure)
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
            frame: typed_frame(frame)?,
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
            changes: wire_changes(&self.changes),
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
            changes: wire_changes(&self.changes),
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
        AnyRequest::Locate(locate) => answer_locate(locate).map(Answer::Locate),
        AnyRequest::Offset(offset) => answer_offset(offset).map(Answer::Offset),
        AnyRequest::Phase(phase) => answer_phase(phase).map(Answer::Phase),
        AnyRequest::Unphase(unphase) => answer_unphase(unphase).map(Answer::Unphase),
        AnyRequest::Coincidence(coincidence) => {
            answer_coincidence(coincidence).map(Answer::Coincidence)
        }
        AnyRequest::Window(window) => answer_window(window).map(Answer::Window),
        AnyRequest::Count(count) => answer_count(count).map(Answer::Count),
        AnyRequest::Pulses(pulses) => answer_pulses(pulses).map(Answer::Pulses),
        AnyRequest::PulseCount(count) => answer_pulse_count(count).map(Answer::PulseCount),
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
///     changes: Vec::new(),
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
///     changes: Vec::new(),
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
        gate_changes(&request.version, &request.changes, Operation::Resolve)?;
        let timeline = validate_timeline(
            &request.version,
            &request.tempo,
            &request.meter,
            &request.beat_grouping,
            &request.sample_rate,
        )?;
        let built = timeline.map(&request.version, &request.changes)?;
        let points = validate_points(&request.points, &built, request.version.position_domain())?;
        let divisions = validate_divisions(&request.divisions, timeline.meter_numerator)?;
        let rounding = validate_rounding(request.frame_rounding.as_deref())?;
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
        gate_changes(&request.version, &request.changes, Operation::Reexpress)?;
        gate_reexpress_positions(request)?;
        let timeline = validate_timeline(
            &request.version,
            &request.tempo,
            &request.meter,
            &request.beat_grouping,
            &request.sample_rate,
        )?;
        let built = timeline.map(&request.version, &request.changes)?;
        let domain = request.version.position_domain();
        let points = validate_reexpress_points(&request.points, &built, domain)?;
        let sample_rates = validate_sample_rates(&request.sample_rates)?;
        let rounding = validate_rounding(request.frame_rounding.as_deref())?;
        let answered =
            reexpress_points(&built, &points, &sample_rates, rounding).map_err(map_point_error)?;
        Ok(reexpress_text(request.version.as_str(), &answered))
    })
}

/// The signs a `reexpress` request may not carry at its version.
fn gate_reexpress_positions(request: &ReexpressRequest) -> Result<(), ContractError> {
    let domain = request.version.position_domain();
    for (index, point) in request.points.iter().enumerate() {
        if let ReexpressPoint::Frame { frame, .. } = point {
            gate_frame(domain, frame, &format!("points[{index}].frame"))?;
        }
    }
    Ok(())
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
        PointError::UnavailableEntries => ContractError::unavailable_entries(),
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

/// A bar number at `path`: 1 to 1,010,000 (`positive-whole-number` below,
/// `bar-number` above) before 0.6, and from 0.6 -999 to 1,010,000, so bar 0 and
/// the bars before it are valid and one more than 1,000 bars before bar 1 is
/// `pre-roll-bars`.
fn validate_bar(
    number: &WholeNumber,
    path: &str,
    domain: PositionDomain,
) -> Result<i64, ContractError> {
    let bar = whole_input(number);
    if domain == PositionDomain::Signed && number.is_negative() {
        return number
            .digits()
            .parse::<u64>()
            .ok()
            .filter(|below| *below <= PRE_ROLL_FLOOR_MAGNITUDE)
            .and_then(|below| i64::try_from(below).ok())
            .map(i64::wrapping_neg)
            .ok_or_else(|| ContractError::pre_roll_limit(path));
    }
    let lowest = match domain {
        PositionDomain::NonNegative => 1,
        PositionDomain::Signed => 0,
    };
    if matches!(bar, WholeInput::Negative)
        || matches!(bar, WholeInput::Value(value) if value < lowest)
    {
        return Err(ContractError::positive_whole_number(path));
    }
    let value = match bar {
        WholeInput::Value(value) => Some(value),
        _ => None,
    };
    value
        .filter(|bar| *bar <= limits::BAR_NUMBER)
        .and_then(|bar| i64::try_from(bar).ok())
        .ok_or_else(|| ContractError::bar_number_limit(path))
}

/// A coordinate at `path`, its parts in order: the bar, the span (against the
/// number of beat spans of that bar's segment), then the fraction.
fn validate_coordinate(
    path: &str,
    coordinate: &CoordinateInput,
    map: &TimelineMap,
    domain: PositionDomain,
) -> Result<Coordinate, ContractError> {
    let bar_path = format!("{path}.bar");
    let bar = validate_bar(&coordinate.bar, &bar_path, domain)?;
    let span_path = format!("{path}.span");
    let spans = map.spans_in_bar(bar);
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
    map: &TimelineMap,
    domain: PositionDomain,
) -> Result<Vec<Coordinate>, ContractError> {
    if points.len() > limits::POINTS_PER_REQUEST {
        return Err(ContractError::points_per_request());
    }
    points
        .iter()
        .enumerate()
        .map(|(index, point)| validate_coordinate(&format!("points[{index}]"), point, map, domain))
        .collect()
}

/// The points of a `reexpress` request: the count first, then each point in
/// order: a coordinate as in `resolve`, or a frame (judged against the bound)
/// and its remainder.
fn validate_reexpress_points(
    points: &[ReexpressPoint],
    map: &TimelineMap,
    domain: PositionDomain,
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
                    validate_coordinate(&format!("{path}.coordinate"), coordinate, map, domain)
                        .map(PointInput::Coordinate)
                }
                ReexpressPoint::Frame { frame, remainder } => {
                    let whole = signed_value(frame, &format!("{path}.frame"))?;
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
        points: resolved.points().iter().map(resolved_position).collect(),
        unavailable_spans: unavailable_text(resolved.unavailable_spans()),
    }
}

/// A resolved position as the contract writes it.
fn resolved_position(point: &ResolvedPoint) -> wire::Position {
    position_text(
        point.coordinate(),
        &point.time(),
        point.elapsed_seconds(),
        point.frames(),
        point.nearest_frame(),
        point.divisions(),
    )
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

// ---------------------------------------------------------------------------
// The 0.3 operations: `locate` and `offset` (contract 0.3)
// ---------------------------------------------------------------------------

/// A signed fraction in a typed 0.3 request, in any terms (`-6/16` is `-3/8`).
/// Its numerator is an `i128`, so `-2^127` can be written and is refused at its
/// own field path, as on the wire (a magnitude above `2^127 - 1`), never
/// wrapped or narrowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedSignedFraction {
    /// The numerator, negative for a move back in time.
    pub numerator: i128,
    /// The denominator: 1 or more.
    pub denominator: u128,
}

/// A duration in a typed `offset` item: a signed amount in one of the five
/// units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedDuration {
    /// The amount.
    pub amount: TypedSignedFraction,
    /// The unit the amount is in.
    pub unit: DurationUnit,
}

/// One item of a typed `offset` request: a coordinate and a duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedOffsetItem {
    /// The coordinate to start from.
    pub from: TypedCoordinate,
    /// The duration to move by.
    pub by: TypedDuration,
}

/// A time in a typed `locate` request: a frame position, or an amount of
/// seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypedTime {
    /// `frame + remainder` frames at the request's `sample_rate`.
    Frame {
        /// The whole frame (`unrepresentable-value` above `2^127 - 1` in
        /// magnitude); negative only from version 0.6 (`decimal-text` before).
        frame: i128,
        /// The part of a frame after it, below 1; `None` is `0/1`.
        remainder: Option<TypedFraction>,
    },
    /// `seconds x sample_rate` frames, exactly: any fraction, negative only from
    /// version 0.6 (`decimal-text` before).
    Seconds(TypedSignedFraction),
}

/// A `locate` request in the Rust caller's form (contract 0.3): the timeline
/// fields of [`TypedGridRequest`], the times to locate and the optional
/// divisions and rounding. It means exactly what the wire request means and is
/// checked by the same code. The version is text, as for the grid; the
/// operation exists from `"0.3"` only, so `"0.2"` is refused as a 0.2 request
/// that names it is (`allowed-value` on `operation`) and `"0.1"` with
/// `unknown-field`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedLocateRequest {
    /// The contract version the request names (`0.3`).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
    /// Frames a second: 1 to 1,000,000.
    pub sample_rate: u64,
    /// The timeline changes (contract 0.7); empty for none.
    pub changes: Vec<TypedChange>,
    /// The times, all of them, in order, with repeats: at most 10,000, counted
    /// as supplied (`limit-exceeded`, `points-per-request`). An empty list is
    /// valid.
    pub times: Vec<TypedTime>,
    /// The divisions to quantize to, as supplied; an empty list is valid and
    /// means no quantization.
    pub divisions: Vec<u64>,
    /// Whether every position carries the nearest whole frame.
    pub frame_rounding: FrameRounding,
}

/// An `offset` request in the Rust caller's form (contract 0.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedOffsetRequest {
    /// The contract version the request names (`0.3`).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
    /// Frames a second: 1 to 1,000,000.
    pub sample_rate: u64,
    /// The timeline changes (contract 0.7); empty for none.
    pub changes: Vec<TypedChange>,
    /// The items, all of them, in order, with repeats: at most 10,000. An empty
    /// list is valid.
    pub items: Vec<TypedOffsetItem>,
    /// The divisions that decide each target's `divisions` list; they add no
    /// points.
    pub divisions: Vec<u64>,
    /// Whether every target carries the nearest whole frame.
    pub frame_rounding: FrameRounding,
}

fn typed_signed_fraction(
    fraction: TypedSignedFraction,
) -> Result<SignedFractionInput, ContractError> {
    Ok(SignedFractionInput {
        numerator: SignedExactText::parse(&fraction.numerator.to_string())
            .ok_or_else(ContractError::engine_failure)?,
        denominator: typed_exact(fraction.denominator)?,
    })
}

fn typed_time(time: TypedTime) -> Result<TimeInput, ContractError> {
    Ok(match time {
        TypedTime::Frame { frame, remainder } => TimeInput::Frame {
            frame: typed_frame(frame)?,
            remainder: remainder.map(typed_fraction).transpose()?,
        },
        TypedTime::Seconds(fraction) => TimeInput::Seconds(typed_signed_fraction(fraction)?),
    })
}

fn typed_offset_item(item: TypedOffsetItem) -> Result<OffsetItem, ContractError> {
    Ok(OffsetItem {
        from: typed_coordinate(item.from)?,
        by: wire::DurationInput {
            amount: typed_signed_fraction(item.by.amount)?,
            unit: item.by.unit.as_str().to_owned(),
        },
    })
}

impl TypedLocateRequest {
    /// The one conversion into the internal form: the version first, then each
    /// part in its wire form.
    fn to_request(&self) -> Result<LocateRequest, ContractError> {
        Ok(LocateRequest {
            version: typed_version(&self.version)?,
            changes: wire_changes(&self.changes),
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            times: self
                .times
                .iter()
                .copied()
                .map(typed_time)
                .collect::<Result<_, _>>()?,
            divisions: wire_numbers(&self.divisions),
            frame_rounding: wire_rounding(self.frame_rounding),
        })
    }
}

impl TypedOffsetRequest {
    /// The one conversion into the internal form.
    fn to_request(&self) -> Result<OffsetRequest, ContractError> {
        Ok(OffsetRequest {
            version: typed_version(&self.version)?,
            changes: wire_changes(&self.changes),
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            items: self
                .items
                .iter()
                .copied()
                .map(typed_offset_item)
                .collect::<Result<_, _>>()?,
            divisions: wire_numbers(&self.divisions),
            frame_rounding: wire_rounding(self.frame_rounding),
        })
    }
}

/// Answers a typed `locate` request: the version is checked first, then the
/// request goes through the same path as a decoded one ([`answer_locate`]).
///
/// # Errors
/// One [`ContractError`], as for [`answer_locate`]; a malformed version is
/// `version-format`, an unsupported one `unsupported-version`, and a version
/// before `0.3` refuses the operation.
///
/// # Examples
///
/// ```
/// use timetravel_engine::api::{
///     TypedLocateRequest, TypedMeter, TypedTempo, TypedTime, answer_locate_typed,
/// };
/// use timetravel_engine::generator::FrameRounding;
/// use timetravel_engine::timeline::CountedNote;
///
/// // Frame 4,400 at 120 quarter-note BPM and 48 kHz, quantized to the 1/5 and
/// // 1/6 ticks (4,800 and 4,000 frames): exactly between them, so the later
/// // tick, with a residual of -400 frames (`fixtures/locate/`).
/// let request = TypedLocateRequest {
///     version: "0.3".to_owned(),
///     changes: Vec::new(),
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
///     times: vec![TypedTime::Frame {
///         frame: 4_400,
///         remainder: None,
///     }],
///     divisions: vec![5, 6],
///     frame_rounding: FrameRounding::Off,
/// };
/// let Ok(result) = answer_locate_typed(&request) else {
///     panic!("the request is valid");
/// };
/// let entry = &result.located[0];
/// let tick = entry.nearest_tick.as_ref().expect("a nearest tick");
/// assert_eq!(tick.time.frame, "4800");
/// let residual = entry.residual.as_ref().expect("a residual");
/// assert_eq!((residual.numerator.as_str(), residual.denominator.as_str()), ("-400", "1"));
/// ```
pub fn answer_locate_typed(request: &TypedLocateRequest) -> Result<LocateResult, ContractError> {
    answer_locate(&request.to_request()?)
}

/// Answers a typed `offset` request: the version is checked first, then the
/// request goes through the same path as a decoded one ([`answer_offset`]).
///
/// # Errors
/// One [`ContractError`], as for [`answer_offset`].
///
/// # Examples
///
/// ```
/// use timetravel_contract::DurationUnit;
/// use timetravel_engine::api::{
///     TypedCoordinate, TypedDuration, TypedFraction, TypedMeter, TypedOffsetItem,
///     TypedOffsetRequest, TypedSignedFraction, TypedTempo, answer_offset_typed,
/// };
/// use timetravel_engine::generator::FrameRounding;
/// use timetravel_engine::timeline::CountedNote;
///
/// // A dotted eighth (3/16 of a whole note, 18,000 frames at 120 BPM and
/// // 48 kHz) after three quarters of the first beat: span 2, halfway in
/// // (`fixtures/offset/offset-dotted-eighth-over-a-beat.json`).
/// let request = TypedOffsetRequest {
///     version: "0.3".to_owned(),
///     changes: Vec::new(),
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
///     items: vec![TypedOffsetItem {
///         from: TypedCoordinate {
///             bar: 1,
///             span: 1,
///             fraction: TypedFraction {
///                 numerator: 3,
///                 denominator: 4,
///             },
///         },
///         by: TypedDuration {
///             amount: TypedSignedFraction {
///                 numerator: 3,
///                 denominator: 16,
///             },
///             unit: DurationUnit::WholeNotes,
///         },
///     }],
///     divisions: vec![],
///     frame_rounding: FrameRounding::Off,
/// };
/// let Ok(result) = answer_offset_typed(&request) else {
///     panic!("the request is valid");
/// };
/// let point = &result.points[0];
/// assert_eq!(point.coordinate.span, 2);
/// assert_eq!(point.time.frame, "36000");
/// assert_eq!(point.coordinate.fraction.numerator, "1");
/// assert_eq!(point.coordinate.fraction.denominator, "2");
/// ```
pub fn answer_offset_typed(request: &TypedOffsetRequest) -> Result<OffsetResult, ContractError> {
    answer_offset(&request.to_request()?)
}

/// Checks the version of a request of a later operation (`locate` and `offset`
/// from 0.3, `phase`, `unphase`, `coincidence`, `window` and `count` from 0.4)
/// and that the version defines the operation, then runs `body`; an error it
/// returns carries the request's version (D2). A request built with a version
/// that does not define the operation is refused as a request of that version
/// that names it is (`allowed-value` on `operation`, with that version's
/// wording, or `unknown-field` for 0.1).
fn answer_gated<T>(
    version: &ContractVersion,
    operation: Operation,
    body: impl FnOnce() -> Result<T, ContractError>,
) -> Result<T, ContractError> {
    if !version.is_supported() {
        return Err(ContractError::unsupported_version(version.as_str()));
    }
    if !version.operations().contains(&operation) {
        return Err(if version.is_0_1() {
            ContractError::unknown_field("operation")
        } else {
            ContractError::operation_allowed_value_in(version).at_version(version)
        });
    }
    body().map_err(|error| error.at_version(version))
}

/// Answers a `locate` request in its decoded form: the version, the timeline
/// fields in their fixed order, then `times`, `divisions` and `frameRounding`,
/// then the derived values, time by time in request order.
///
/// # Errors
/// One [`ContractError`]: the first problem found. A time's own error names the
/// field (`times[1].remainder`); a located time in a bar above 1,010,000, or
/// whose nearest tick is in one, is `limit-exceeded` (`bar-number`) at
/// `times[i]`, and a time whose reduced output needs a component above
/// `2^127 - 1` is `unrepresentable-value` at `times[i]`. Nothing is returned for
/// any time (decision D5).
pub fn answer_locate(request: &LocateRequest) -> Result<LocateResult, ContractError> {
    answer_gated(&request.version, Operation::Locate, || {
        gate_changes(&request.version, &request.changes, Operation::Locate)?;
        gate_locate_positions(request)?;
        let timeline = validate_timeline(
            &request.version,
            &request.tempo,
            &request.meter,
            &request.beat_grouping,
            &request.sample_rate,
        )?;
        let built = timeline.map(&request.version, &request.changes)?;
        let times = validate_times(&request.times)?;
        let divisions = validate_divisions(&request.divisions, timeline.meter_numerator)?;
        let rounding = validate_rounding(request.frame_rounding.as_deref())?;
        let located = locate_times(
            &built,
            &times,
            &divisions,
            rounding,
            bar_bounds(&request.version),
        )
        .map_err(|error| map_timing_error(error, "times"))?;
        Ok(locate_text(request.version.as_str(), &located))
    })
}

/// Answers an `offset` request in its decoded form: the version, the timeline
/// fields in their fixed order, then `items`, `divisions` and `frameRounding`,
/// then the derived values, item by item in request order.
///
/// # Errors
/// One [`ContractError`], as for [`answer_locate`]. A target before the start
/// of bar 1 is `invalid-field` (`before-origin`) and one in a bar above
/// 1,010,000 is `limit-exceeded` (`bar-number`), both at `items[i].by`; a target
/// whose reduced output needs a component above `2^127 - 1` is
/// `unrepresentable-value` at `items[i]`. The source `from` is a request
/// component, not an output: it need not be a coordinate `resolve` could answer.
pub fn answer_offset(request: &OffsetRequest) -> Result<OffsetResult, ContractError> {
    answer_gated(&request.version, Operation::Offset, || {
        gate_changes(&request.version, &request.changes, Operation::Offset)?;
        let timeline = validate_timeline(
            &request.version,
            &request.tempo,
            &request.meter,
            &request.beat_grouping,
            &request.sample_rate,
        )?;
        let built = timeline.map(&request.version, &request.changes)?;
        let items =
            validate_offset_items(&request.items, &built, request.version.position_domain())?;
        let divisions = validate_divisions(&request.divisions, timeline.meter_numerator)?;
        let rounding = validate_rounding(request.frame_rounding.as_deref())?;
        let resolved = offset_items(
            &built,
            &items,
            &divisions,
            rounding,
            bar_bounds(&request.version),
        )
        .map_err(|error| map_timing_error(error, "items"))?;
        Ok(offset_text(request.version.as_str(), &resolved))
    })
}

/// The signs a `locate` request may not carry at its version.
fn gate_locate_positions(request: &LocateRequest) -> Result<(), ContractError> {
    let domain = request.version.position_domain();
    for (index, time) in request.times.iter().enumerate() {
        match time {
            TimeInput::Frame { frame, .. } => {
                gate_frame(domain, frame, &format!("times[{index}].frame"))?;
            }
            TimeInput::Seconds(seconds) => {
                gate_seconds(domain, seconds, &format!("times[{index}].seconds"))?;
            }
        }
    }
    Ok(())
}

/// Maps a failed item to the contract's error. `list` is `times` or `items`.
/// A located bar or tick above the limit is `bar-number` at the time; an offset
/// target before the origin or above the limit is named at the amount that moved
/// it (`items[i].by`); an output beyond `2^127 - 1` is `unrepresentable-value`
/// at the item; any other fault cannot be caused by a validated request and is
/// an `internal-failure`.
fn map_timing_error(error: TimingError, list: &str) -> ContractError {
    match error {
        TimingError::Timeline(exact) => map_exact_error(exact),
        TimingError::UnavailableEntries => ContractError::unavailable_entries(),
        TimingError::Item { index, fault } => match fault {
            ItemFault::LocatedBar => ContractError::located_bar_limit(&format!("{list}[{index}]")),
            ItemFault::TickBar => ContractError::tick_bar_limit(&format!("{list}[{index}]")),
            ItemFault::BeforeOrigin => ContractError::before_origin(&format!("{list}[{index}].by")),
            ItemFault::PreRoll if list == "times" => {
                ContractError::pre_roll_limit(&format!("{list}[{index}]"))
            }
            ItemFault::PreRoll => ContractError::pre_roll_limit(&format!("{list}[{index}].by")),
            ItemFault::OffsetBar => ContractError::offset_bar_limit(&format!("{list}[{index}].by")),
            ItemFault::Exact(ExactError::Overflow) => {
                ContractError::unrepresentable_at(&format!("{list}[{index}]"))
            }
            ItemFault::Exact(_) => ContractError::engine_failure(),
        },
    }
}

/// A signed exact integer of a request: a magnitude above `2^127 - 1` is
/// `unrepresentable-value` at its own path (R1).
fn signed_value(text: &SignedExactText, path: &str) -> Result<i128, ContractError> {
    if text.exceeds_bound() {
        return Err(ContractError::unrepresentable_at(path));
    }
    text.to_string()
        .parse()
        .map_err(|_| ContractError::engine_failure())
}

/// The amount of a duration at `path` (`items[0].by.amount`): the signed
/// numerator and then the denominator are judged against the bound, then a
/// denominator of 0. Lowest terms.
fn validate_amount(
    path: &str,
    amount: &SignedFractionInput,
) -> Result<ExactFraction, ContractError> {
    let numerator = signed_value(&amount.numerator, &format!("{path}.numerator"))?;
    let denominator_path = format!("{path}.denominator");
    let denominator = exact_value(&amount.denominator, &denominator_path)?;
    if denominator == 0 {
        return Err(ContractError::denominator_positive(&denominator_path));
    }
    ExactFraction::new(numerator, denominator).map_err(|_| ContractError::engine_failure())
}

/// The times of a `locate` request: the count as supplied, before any entry,
/// then each time in order: a frame (judged against the bound) with its
/// remainder, or a seconds fraction.
fn validate_times(times: &[TimeInput]) -> Result<Vec<crate::timing::TimeInput>, ContractError> {
    if times.len() > limits::POINTS_PER_REQUEST {
        return Err(ContractError::entries_per_request("times"));
    }
    times
        .iter()
        .enumerate()
        .map(|(index, time)| {
            let path = format!("times[{index}]");
            match time {
                TimeInput::Frame { frame, remainder } => {
                    let whole = signed_value(frame, &format!("{path}.frame"))?;
                    let remainder = match remainder {
                        Some(fraction) => {
                            validate_fraction(&format!("{path}.remainder"), fraction)?
                        }
                        None => ExactFraction::from_integer(0)
                            .map_err(|_| ContractError::engine_failure())?,
                    };
                    SplitTime::new(whole, remainder)
                        .map(crate::timing::TimeInput::Frame)
                        .map_err(|_| ContractError::engine_failure())
                }
                TimeInput::Seconds(fraction) => {
                    validate_amount(&format!("{path}.seconds"), fraction)
                        .map(crate::timing::TimeInput::Seconds)
                }
            }
        })
        .collect()
}

const fn offset_unit(unit: DurationUnit) -> OffsetUnit {
    match unit {
        DurationUnit::Frames => OffsetUnit::Frames,
        DurationUnit::Seconds => OffsetUnit::Seconds,
        DurationUnit::WholeNotes => OffsetUnit::WholeNotes,
        DurationUnit::Bars => OffsetUnit::Bars,
        DurationUnit::Spans => OffsetUnit::Spans,
    }
}

/// The items of an `offset` request: the count as supplied, before any entry,
/// then each item in order, its parts in the contract's order: the coordinate
/// (bar, span, fraction), the amount (numerator, denominator) and the unit.
fn validate_offset_items(
    items: &[OffsetItem],
    map: &TimelineMap,
    domain: PositionDomain,
) -> Result<Vec<OffsetInput>, ContractError> {
    if items.len() > limits::POINTS_PER_REQUEST {
        return Err(ContractError::entries_per_request("items"));
    }
    items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let path = format!("items[{index}]");
            let from = validate_coordinate(&format!("{path}.from"), &item.from, map, domain)?;
            let amount = validate_amount(&format!("{path}.by.amount"), &item.by.amount)?;
            let unit = DurationUnit::from_name(&item.by.unit)
                .ok_or_else(|| ContractError::allowed_value(&format!("{path}.by.unit")))?;
            Ok(OffsetInput {
                from,
                amount,
                unit: offset_unit(unit),
            })
        })
        .collect()
}

fn signed_text(value: ExactFraction) -> wire::SignedFraction {
    wire::SignedFraction {
        numerator: value.numerator().to_string(),
        denominator: value.denominator().to_string(),
    }
}

fn locate_text(version: &str, located: &Located) -> LocateResult {
    LocateResult {
        version: version.to_owned(),
        located: located
            .entries()
            .iter()
            .map(|entry| wire::LocatedTime {
                point: resolved_position(entry.point()),
                nearest_tick: entry.nearest_tick().map(resolved_position),
                residual: entry.residual().map(signed_text),
            })
            .collect(),
        unavailable_spans: unavailable_text(located.unavailable_spans()),
    }
}

fn offset_text(version: &str, resolved: &Resolved) -> OffsetResult {
    OffsetResult {
        version: version.to_owned(),
        points: resolved.points().iter().map(resolved_position).collect(),
        unavailable_spans: unavailable_text(resolved.unavailable_spans()),
    }
}

// ---------------------------------------------------------------------------
// The 0.4 operations: `window`, `count`, `phase`, `unphase`, `coincidence`
// ---------------------------------------------------------------------------

/// The window of a typed `window` or `count` request: the half-open range of
/// whole frames `[first_frame, end_frame_exclusive)`. Its parts are `i128`, so a
/// value whose magnitude is beyond `2^127 - 1` (only `-2^127`) can be written and
/// is refused at its own field path, as on the wire, never wrapped or narrowed;
/// a negative part is read from version 0.6 only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedWindow {
    /// The first frame of the window: negative only from version 0.6
    /// (`decimal-text` before), and no lower than the start of bar -999
    /// (`limit-exceeded`, `pre-roll-bars`).
    pub first_frame: i128,
    /// The first frame after the window: at or after `first_frame` (`invalid-field`,
    /// rule `allowed-range` at `window.endFrameExclusive`) and at most the endpoint
    /// of the timeline for the assignment (`limit-exceeded`, `bar-number`).
    pub end_frame_exclusive: i128,
}

/// A `window` request in the Rust caller's form (contract 0.4): the timeline
/// fields of [`TypedGridRequest`], the window, the divisions, how a tick is
/// assigned to a window and the rounding. It means exactly what the wire request
/// means and is checked by the same code. The operation exists from `"0.4"`
/// only: an earlier version is refused as a request of that version that names it
/// is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedWindowRequest {
    /// The contract version the request names (`0.4`).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
    /// Frames a second: 1 to 1,000,000.
    pub sample_rate: u64,
    /// The timeline changes (contract 0.7); empty for none.
    pub changes: Vec<TypedChange>,
    /// The window.
    pub window: TypedWindow,
    /// The divisions, as supplied; an empty list is valid and gives no positions.
    pub divisions: Vec<u64>,
    /// How a tick is assigned to a window: by its exact time ([`Assign::Time`], the
    /// wire default) or by its nearest frame ([`Assign::NearestFrame`], which also
    /// puts `nearest_frame` on every position).
    pub assign: Assign,
    /// Whether every position carries the nearest whole frame.
    pub frame_rounding: FrameRounding,
}

/// A `count` request in the Rust caller's form (contract 0.4): a
/// [`TypedWindowRequest`] without a rounding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedCountRequest {
    /// The contract version the request names (`0.4`).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
    /// Frames a second: 1 to 1,000,000.
    pub sample_rate: u64,
    /// The timeline changes (contract 0.7); empty for none.
    pub changes: Vec<TypedChange>,
    /// The window.
    pub window: TypedWindow,
    /// The divisions, as supplied.
    pub divisions: Vec<u64>,
    /// How a tick is assigned to a window.
    pub assign: Assign,
}

/// An instant in a typed 0.4 request (the anchor and the points of `phase`, the
/// anchor of `unphase` and `coincidence`): a coordinate, a frame or seconds. A
/// frame or an amount of seconds may be negative from version 0.6 only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypedInstant {
    /// The time of that coordinate, as `resolve` computes it.
    Coordinate(TypedCoordinate),
    /// `frame + remainder` frames from the origin.
    Frame {
        /// The whole frame (`unrepresentable-value` above `2^127 - 1` in
        /// magnitude); negative only from version 0.6 (`decimal-text` before).
        frame: i128,
        /// The part of a frame after it, below 1; `None` is `0/1`.
        remainder: Option<TypedFraction>,
    },
    /// `seconds x sample_rate` frames, exactly: any fraction, negative only from
    /// version 0.6 (`decimal-text` before).
    Seconds(TypedSignedFraction),
}

/// A cycle length in a typed 0.4 request: an amount above zero in a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedCycleLength {
    /// The amount: above zero (`invalid-field`, rule `greater-than-zero`, at
    /// `cycleLength.amount`), terms in any form.
    pub amount: TypedFraction,
    /// The unit the amount is in.
    pub unit: DurationUnit,
}

/// A `phase` request in the Rust caller's form (contract 0.4): the timeline
/// fields of [`TypedGridRequest`], the cycle length, the anchor and the instants
/// to phase. Every field must be given: the typed request has no default, so the
/// anchor is written (the origin is bar 1, span 1, fraction 0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedPhaseRequest {
    /// The contract version the request names (`0.4`).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
    /// Frames a second: 1 to 1,000,000.
    pub sample_rate: u64,
    /// The timeline changes (contract 0.7); empty for none.
    pub changes: Vec<TypedChange>,
    /// The length of one cycle.
    pub cycle_length: TypedCycleLength,
    /// Where cycle 0 starts.
    pub anchor: TypedInstant,
    /// The instants, all of them, in order, with repeats: at most 10,000, counted
    /// as supplied (`limit-exceeded`, `points-per-request`). An empty list is
    /// valid.
    pub points: Vec<TypedInstant>,
}

/// One item of a typed `unphase` request: a cycle index and a phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedUnphaseItem {
    /// The cycle index, negative before the anchor (`unrepresentable-value`
    /// beyond a magnitude of `2^127 - 1`).
    pub cycle: i128,
    /// The phase: at least 0 and below 1 (`allowed-range` at `items[i].phase`).
    pub phase: TypedFraction,
}

/// An `unphase` request in the Rust caller's form (contract 0.4), the inverse of
/// `phase`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedUnphaseRequest {
    /// The contract version the request names (`0.4`).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
    /// Frames a second: 1 to 1,000,000.
    pub sample_rate: u64,
    /// The timeline changes (contract 0.7); empty for none.
    pub changes: Vec<TypedChange>,
    /// The length of one cycle.
    pub cycle_length: TypedCycleLength,
    /// Where cycle 0 starts.
    pub anchor: TypedInstant,
    /// The items, all of them, in order, with repeats: at most 10,000.
    pub items: Vec<TypedUnphaseItem>,
    /// The divisions that decide each position's `divisions` and the unavailable
    /// spans; they add no points.
    pub divisions: Vec<u64>,
    /// Whether every position carries the nearest whole frame.
    pub frame_rounding: FrameRounding,
}

/// A `coincidence` request in the Rust caller's form (contract 0.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedCoincidenceRequest {
    /// The contract version the request names (`0.4`).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
    /// Frames a second: 1 to 1,000,000.
    pub sample_rate: u64,
    /// The timeline changes (contract 0.7); empty for none.
    pub changes: Vec<TypedChange>,
    /// The cycle lengths, 1 to 16, all starting at the one anchor.
    pub cycle_lengths: Vec<TypedCycleLength>,
    /// The one shared start.
    pub anchor: TypedInstant,
    /// How many coincidence points to list, 0 to 1,000; 0 lists none and returns
    /// the period alone. On the wire an omitted `count` is 3.
    pub count: u64,
    /// The divisions that decide each point's `divisions` and the unavailable
    /// spans.
    pub divisions: Vec<u64>,
    /// Whether every point carries the nearest whole frame.
    pub frame_rounding: FrameRounding,
}

fn typed_window(window: TypedWindow) -> Result<WindowSpec, ContractError> {
    Ok(WindowSpec {
        first_frame: typed_frame(window.first_frame)?,
        end_frame_exclusive: typed_frame(window.end_frame_exclusive)?,
    })
}

fn typed_instant(instant: TypedInstant) -> Result<InstantInput, ContractError> {
    Ok(match instant {
        TypedInstant::Coordinate(coordinate) => {
            InstantInput::Coordinate(typed_coordinate(coordinate)?)
        }
        TypedInstant::Frame { frame, remainder } => InstantInput::Frame {
            frame: typed_frame(frame)?,
            remainder: remainder.map(typed_fraction).transpose()?,
        },
        TypedInstant::Seconds(fraction) => InstantInput::Seconds(typed_signed_fraction(fraction)?),
    })
}

fn typed_cycle_length(cycle: TypedCycleLength) -> Result<CycleLengthInput, ContractError> {
    Ok(CycleLengthInput {
        amount: typed_fraction(cycle.amount)?,
        unit: cycle.unit.as_str().to_owned(),
    })
}

fn typed_unphase_item(item: TypedUnphaseItem) -> Result<UnphaseItem, ContractError> {
    Ok(UnphaseItem {
        cycle: SignedExactText::parse(&item.cycle.to_string())
            .ok_or_else(ContractError::engine_failure)?,
        phase: typed_fraction(item.phase)?,
    })
}

impl TypedWindowRequest {
    /// The one conversion into the internal form: the version first, then each
    /// part in its wire form.
    fn to_request(&self) -> Result<WindowRequest, ContractError> {
        Ok(WindowRequest {
            version: typed_version(&self.version)?,
            changes: wire_changes(&self.changes),
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            window: typed_window(self.window)?,
            divisions: wire_numbers(&self.divisions),
            assign: Some(self.assign.as_str().to_owned()),
            frame_rounding: wire_rounding(self.frame_rounding),
        })
    }
}

impl TypedCountRequest {
    /// The one conversion into the internal form.
    fn to_request(&self) -> Result<CountRequest, ContractError> {
        Ok(CountRequest {
            version: typed_version(&self.version)?,
            changes: wire_changes(&self.changes),
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            window: typed_window(self.window)?,
            divisions: wire_numbers(&self.divisions),
            assign: Some(self.assign.as_str().to_owned()),
        })
    }
}

impl TypedPhaseRequest {
    /// The one conversion into the internal form.
    fn to_request(&self) -> Result<PhaseRequest, ContractError> {
        Ok(PhaseRequest {
            version: typed_version(&self.version)?,
            changes: wire_changes(&self.changes),
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            cycle_length: typed_cycle_length(self.cycle_length)?,
            anchor: Some(typed_instant(self.anchor)?),
            points: self
                .points
                .iter()
                .copied()
                .map(typed_instant)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl TypedUnphaseRequest {
    /// The one conversion into the internal form.
    fn to_request(&self) -> Result<UnphaseRequest, ContractError> {
        Ok(UnphaseRequest {
            version: typed_version(&self.version)?,
            changes: wire_changes(&self.changes),
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            cycle_length: typed_cycle_length(self.cycle_length)?,
            anchor: Some(typed_instant(self.anchor)?),
            items: self
                .items
                .iter()
                .copied()
                .map(typed_unphase_item)
                .collect::<Result<_, _>>()?,
            divisions: wire_numbers(&self.divisions),
            frame_rounding: wire_rounding(self.frame_rounding),
        })
    }
}

impl TypedCoincidenceRequest {
    /// The one conversion into the internal form.
    fn to_request(&self) -> Result<CoincidenceRequest, ContractError> {
        Ok(CoincidenceRequest {
            version: typed_version(&self.version)?,
            changes: wire_changes(&self.changes),
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            cycle_lengths: self
                .cycle_lengths
                .iter()
                .copied()
                .map(typed_cycle_length)
                .collect::<Result<_, _>>()?,
            anchor: Some(typed_instant(self.anchor)?),
            count: Some(WholeNumber::from(self.count)),
            divisions: wire_numbers(&self.divisions),
            frame_rounding: wire_rounding(self.frame_rounding),
        })
    }
}

/// Answers a typed `window` request: the version is checked first, then the
/// request goes through the same path as a decoded one ([`answer_window`]).
///
/// The positions are the grid's ticks whose exact time (or nearest frame, under
/// [`Assign::NearestFrame`]) lies in the half-open window, restricted to the
/// timeline `[0, L)`. This typed entry has no JSON, no byte cap and no encoded
/// size: it is the path for a scheduler that prepares windows ahead of playback.
///
/// # Errors
/// One [`ContractError`], as for [`answer_window`]; a malformed version is
/// `version-format`, an unsupported one `unsupported-version`, and a version
/// before `0.4` refuses the operation.
///
/// # Examples
///
/// ```
/// use timetravel_contract::Assign;
/// use timetravel_engine::api::{
///     TypedMeter, TypedTempo, TypedWindow, TypedWindowRequest, answer_window_typed,
/// };
/// use timetravel_engine::generator::FrameRounding;
/// use timetravel_engine::timeline::CountedNote;
///
/// // 120 quarter-note BPM, 4/4, 48 kHz, divisions 5 and 6, frames [3,600, 6,000):
/// // the 1/6 tick at frame 4,000 and the 1/5 tick at frame 4,800
/// // (`fixtures/window/window-adjacent-blocks-tile-whole.json`).
/// let request = TypedWindowRequest {
///     version: "0.4".to_owned(),
///     changes: Vec::new(),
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
///     window: TypedWindow {
///         first_frame: 3_600,
///         end_frame_exclusive: 6_000,
///     },
///     divisions: vec![5, 6],
///     assign: Assign::Time,
///     frame_rounding: FrameRounding::Off,
/// };
/// let Ok(result) = answer_window_typed(&request) else {
///     panic!("the request is valid");
/// };
/// assert_eq!(result.window.frame_count, "2400");
/// assert_eq!(result.positions.len(), 2);
/// assert_eq!(result.positions[0].time.frame, "4000");
/// assert_eq!(result.positions[0].divisions, [6]);
/// assert_eq!(result.positions[1].time.frame, "4800");
/// assert_eq!(result.positions[1].divisions, [5]);
/// ```
pub fn answer_window_typed(request: &TypedWindowRequest) -> Result<WindowResult, ContractError> {
    answer_window(&request.to_request()?)
}

/// Answers a typed `count` request: the version is checked first, then the
/// request goes through the same path as a decoded one ([`answer_count`]).
///
/// # Errors
/// One [`ContractError`], as for [`answer_count`].
///
/// # Examples
///
/// ```
/// use timetravel_contract::Assign;
/// use timetravel_engine::api::{
///     TypedCountRequest, TypedMeter, TypedTempo, TypedWindow, answer_count_typed,
/// };
/// use timetravel_engine::timeline::CountedNote;
///
/// // A million bars at 60 BPM and 1 MHz with divisions 1,000,000, 250,000 and 3
/// // hold 4,000,008,000,000 ticks: counted, never built
/// // (`fixtures/count/count-without-expanding.json`).
/// let request = TypedCountRequest {
///     version: "0.4".to_owned(),
///     changes: Vec::new(),
///     tempo: TypedTempo {
///         value: "60".to_owned(),
///         note: CountedNote::Quarter,
///         dotted: false,
///     },
///     meter: TypedMeter {
///         numerator: 4,
///         denominator: 4,
///     },
///     beat_grouping: vec![1, 1, 1, 1],
///     sample_rate: 1_000_000,
///     window: TypedWindow {
///         first_frame: 0,
///         end_frame_exclusive: 4_000_000_000_000,
///     },
///     divisions: vec![1_000_000, 250_000, 3],
///     assign: Assign::Time,
/// };
/// let Ok(result) = answer_count_typed(&request) else {
///     panic!("the request is valid");
/// };
/// assert_eq!(result.count, "4000008000000");
/// ```
pub fn answer_count_typed(request: &TypedCountRequest) -> Result<CountResult, ContractError> {
    answer_count(&request.to_request()?)
}

/// Answers a typed `phase` request: the version is checked first, then the
/// request goes through the same path as a decoded one ([`answer_phase`]).
///
/// # Errors
/// One [`ContractError`], as for [`answer_phase`].
///
/// # Examples
///
/// ```
/// use timetravel_contract::DurationUnit;
/// use timetravel_engine::api::{
///     TypedCoordinate, TypedCycleLength, TypedFraction, TypedInstant, TypedMeter,
///     TypedPhaseRequest, TypedTempo, answer_phase_typed,
/// };
/// use timetravel_engine::timeline::CountedNote;
///
/// // A cycle of one bar at 128 BPM and 44.1 kHz is 82,687.5 frames: frame
/// // 82,688 is 1/165,375 of the way through cycle 1
/// // (`fixtures/phase/phase-loop-of-82687-and-a-half-frames.json`).
/// let request = TypedPhaseRequest {
///     version: "0.4".to_owned(),
///     changes: Vec::new(),
///     tempo: TypedTempo {
///         value: "128".to_owned(),
///         note: CountedNote::Quarter,
///         dotted: false,
///     },
///     meter: TypedMeter {
///         numerator: 4,
///         denominator: 4,
///     },
///     beat_grouping: vec![1, 1, 1, 1],
///     sample_rate: 44_100,
///     cycle_length: TypedCycleLength {
///         amount: TypedFraction {
///             numerator: 1,
///             denominator: 1,
///         },
///         unit: DurationUnit::Bars,
///     },
///     anchor: TypedInstant::Coordinate(TypedCoordinate {
///         bar: 1,
///         span: 1,
///         fraction: TypedFraction {
///             numerator: 0,
///             denominator: 1,
///         },
///     }),
///     points: vec![TypedInstant::Frame {
///         frame: 82_688,
///         remainder: None,
///     }],
/// };
/// let Ok(result) = answer_phase_typed(&request) else {
///     panic!("the request is valid");
/// };
/// assert_eq!(result.loop_cycles.as_deref(), Some("2"));
/// assert_eq!(result.loop_frames.as_deref(), Some("165375"));
/// assert_eq!(result.points[0].cycle, "1");
/// assert_eq!(result.points[0].phase.numerator, "1");
/// assert_eq!(result.points[0].phase.denominator, "165375");
/// ```
pub fn answer_phase_typed(request: &TypedPhaseRequest) -> Result<PhaseResult, ContractError> {
    answer_phase(&request.to_request()?)
}

/// Answers a typed `unphase` request: the version is checked first, then the
/// request goes through the same path as a decoded one ([`answer_unphase`]).
///
/// # Errors
/// One [`ContractError`], as for [`answer_unphase`].
pub fn answer_unphase_typed(request: &TypedUnphaseRequest) -> Result<UnphaseResult, ContractError> {
    answer_unphase(&request.to_request()?)
}

/// Answers a typed `coincidence` request: the version is checked first, then the
/// request goes through the same path as a decoded one ([`answer_coincidence`]).
///
/// # Errors
/// One [`ContractError`], as for [`answer_coincidence`].
///
/// # Examples
///
/// ```
/// use timetravel_contract::DurationUnit;
/// use timetravel_engine::api::{
///     TypedCoincidenceRequest, TypedCoordinate, TypedCycleLength, TypedFraction,
///     TypedInstant, TypedMeter, TypedTempo, answer_coincidence_typed,
/// };
/// use timetravel_engine::generator::FrameRounding;
/// use timetravel_engine::timeline::CountedNote;
///
/// // Cycles of a third and a quarter of a bar meet every bar
/// // (`fixtures/coincidence/coincidence-3-against-4.json`).
/// let cycle = |denominator| TypedCycleLength {
///     amount: TypedFraction {
///         numerator: 1,
///         denominator,
///     },
///     unit: DurationUnit::Bars,
/// };
/// let request = TypedCoincidenceRequest {
///     version: "0.4".to_owned(),
///     changes: Vec::new(),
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
///     cycle_lengths: vec![cycle(3), cycle(4)],
///     anchor: TypedInstant::Coordinate(TypedCoordinate {
///         bar: 1,
///         span: 1,
///         fraction: TypedFraction {
///             numerator: 0,
///             denominator: 1,
///         },
///     }),
///     count: 3,
///     divisions: vec![],
///     frame_rounding: FrameRounding::Off,
/// };
/// let Ok(result) = answer_coincidence_typed(&request) else {
///     panic!("the request is valid");
/// };
/// assert_eq!(result.period_frames.as_ref().map(|f| f.numerator.as_str()), Some("96000"));
/// assert_eq!(result.points[2].time.frame, "192000");
/// ```
pub fn answer_coincidence_typed(
    request: &TypedCoincidenceRequest,
) -> Result<CoincidenceResult, ContractError> {
    answer_coincidence(&request.to_request()?)
}

/// A request's window: the first frame and the end of the range. Both must be
/// within `2^127 - 1` (judged as written, at their own paths), then the end must
/// be at or after the first frame (`allowed-range` at `window.endFrameExclusive`).
fn validate_window(window: &WindowSpec) -> Result<(i128, i128), ContractError> {
    let first = signed_value(&window.first_frame, "window.firstFrame")?;
    let end = signed_value(&window.end_frame_exclusive, "window.endFrameExclusive")?;
    if end < first {
        return Err(ContractError::window_end_before_first());
    }
    Ok((first, end))
}

/// The `assign` word: `time` when omitted, otherwise one of the two.
fn validate_assign(word: Option<&str>) -> Result<Assignment, ContractError> {
    match word.map(Assign::from_name) {
        None | Some(Some(Assign::Time)) => Ok(Assignment::Time),
        Some(Some(Assign::NearestFrame)) => Ok(Assignment::NearestFrame),
        Some(None) => Err(ContractError::allowed_value("assign")),
    }
}

/// Whether canonical exact text is zero.
fn is_zero_text(text: &ExactText) -> bool {
    text.as_str() == "0"
}

/// A cycle length at `path` (`cycleLength`, `cycleLengths[1]`), its checks in the
/// order of contract 2.8, step 6: a denominator of 1 or more (`positive-whole-
/// number` at `.amount.denominator`), an amount above zero (`greater-than-zero`
/// at `.amount`), each component within `2^127 - 1` (`unrepresentable-value` at
/// its own path, numerator then denominator), then the unit (`allowed-value`).
fn validate_cycle_length(
    path: &str,
    cycle: &CycleLengthInput,
) -> Result<CycleLength, ContractError> {
    let amount_path = format!("{path}.amount");
    let denominator_path = format!("{amount_path}.denominator");
    if is_zero_text(&cycle.amount.denominator) {
        return Err(ContractError::denominator_positive(&denominator_path));
    }
    if is_zero_text(&cycle.amount.numerator) {
        return Err(ContractError::greater_than_zero_at(&amount_path));
    }
    let numerator = exact_value(&cycle.amount.numerator, &format!("{amount_path}.numerator"))?;
    let denominator = exact_value(&cycle.amount.denominator, &denominator_path)?;
    let unit = DurationUnit::from_name(&cycle.unit)
        .ok_or_else(|| ContractError::allowed_value(&format!("{path}.unit")))?;
    let amount =
        ExactFraction::new(numerator, denominator).map_err(|_| ContractError::engine_failure())?;
    Ok(CycleLength {
        amount,
        unit: offset_unit(unit),
    })
}

/// An instant at `path` (`anchor`, `points[0]`): a coordinate (its bar, span and
/// fraction, at `{path}.coordinate…`), a frame with its remainder, or seconds. The
/// bar a frame or seconds reaches is a derived value, found with the instants.
fn validate_instant(
    path: &str,
    instant: &InstantInput,
    map: &TimelineMap,
    domain: PositionDomain,
) -> Result<Instant, ContractError> {
    match instant {
        InstantInput::Coordinate(coordinate) => {
            validate_coordinate(&format!("{path}.coordinate"), coordinate, map, domain)
                .map(Instant::Coordinate)
        }
        InstantInput::Frame { frame, remainder } => {
            let whole = signed_value(frame, &format!("{path}.frame"))?;
            let remainder = match remainder {
                Some(fraction) => validate_fraction(&format!("{path}.remainder"), fraction)?,
                None => {
                    ExactFraction::from_integer(0).map_err(|_| ContractError::engine_failure())?
                }
            };
            SplitTime::new(whole, remainder)
                .map(Instant::Frame)
                .map_err(|_| ContractError::engine_failure())
        }
        InstantInput::Seconds(fraction) => {
            validate_amount(&format!("{path}.seconds"), fraction).map(Instant::Seconds)
        }
    }
}

/// The anchor: the instant given, or the origin (bar 1, span 1, fraction 0).
fn validate_anchor(
    anchor: Option<&InstantInput>,
    map: &TimelineMap,
    domain: PositionDomain,
) -> Result<Instant, ContractError> {
    match anchor {
        Some(instant) => validate_instant("anchor", instant, map, domain),
        None => Ok(Instant::Coordinate(Coordinate::new(
            1,
            1,
            ExactFraction::from_integer(0).map_err(|_| ContractError::engine_failure())?,
        ))),
    }
}

/// The instants of a `phase` request, each in order.
fn validate_instants(
    points: &[InstantInput],
    map: &TimelineMap,
    domain: PositionDomain,
) -> Result<Vec<Instant>, ContractError> {
    points
        .iter()
        .enumerate()
        .map(|(index, point)| validate_instant(&format!("points[{index}]"), point, map, domain))
        .collect()
}

/// The items of an `unphase` request, each in order: the cycle index (judged
/// against the bound at `items[i].cycle`) and the phase (its bound, a
/// denominator of 1 or more and a value below 1, at `items[i].phase`).
fn validate_unphase_items(items: &[UnphaseItem]) -> Result<Vec<UnphaseInput>, ContractError> {
    items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let cycle = signed_value(&item.cycle, &format!("items[{index}].cycle"))?;
            let phase = validate_fraction(&format!("items[{index}].phase"), &item.phase)?;
            Ok(UnphaseInput { cycle, phase })
        })
        .collect()
}

/// The `count` of a `coincidence` request: 3 when omitted, otherwise 0 to 1,000
/// (below 0 is `allowed-range`, above is `limit-exceeded`).
fn validate_coincidence_count(count: Option<&WholeNumber>) -> Result<u64, ContractError> {
    let Some(count) = count else {
        return Ok(3);
    };
    match whole_input(count) {
        WholeInput::Negative => Err(ContractError::coincidence_count_range()),
        WholeInput::TooLarge => Err(ContractError::coincidence_count_limit()),
        WholeInput::Value(value) => {
            if usize::try_from(value).is_ok_and(|value| value <= limits::COINCIDENCE_COUNT) {
                Ok(value)
            } else {
                Err(ContractError::coincidence_count_limit())
            }
        }
    }
}

/// Which operation a cycle error belongs to: it decides the field paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CycleOperation {
    Phase,
    Unphase,
    Coincidence,
}

/// Maps a failed anchor, cycle summary, period or item to the contract's error.
/// An anchor or a derived instant in a bar above 1,010,000 is `limit-exceeded`
/// (`bar-number`); an `unphase` position before the origin is `before-origin` and
/// one past the last bar a bar limit, both at `items[i].cycle`; a coincidence point
/// past the last bar is a bar limit at `count`; an output beyond `2^127 - 1` is
/// `unrepresentable-value` at the item (the cycle length, the cycle lengths for a
/// period, or `count` for a coincidence point). Any other fault cannot be caused
/// by a validated request and is an `internal-failure`.
fn map_cycle_error(error: CycleError, operation: CycleOperation) -> ContractError {
    match error {
        CycleError::Timeline(exact) => map_exact_error(exact),
        CycleError::Anchor(ItemFault::LocatedBar) => ContractError::located_bar_limit("anchor"),
        CycleError::Anchor(ItemFault::PreRoll) => ContractError::pre_roll_limit("anchor"),
        CycleError::Anchor(ItemFault::Exact(ExactError::Overflow)) => {
            ContractError::unrepresentable_at("anchor")
        }
        CycleError::Summary(ExactError::Overflow) => {
            ContractError::unrepresentable_at(if operation == CycleOperation::Coincidence {
                "cycleLengths"
            } else {
                "cycleLength"
            })
        }
        CycleError::Item { index, fault } => match (operation, fault) {
            (CycleOperation::Phase, ItemFault::LocatedBar) => {
                ContractError::located_bar_limit(&format!("points[{index}]"))
            }
            (CycleOperation::Phase, ItemFault::Exact(ExactError::Overflow)) => {
                ContractError::unrepresentable_at(&format!("points[{index}]"))
            }
            (CycleOperation::Phase, ItemFault::PreRoll) => {
                ContractError::pre_roll_limit(&format!("points[{index}]"))
            }
            (CycleOperation::Unphase, ItemFault::PreRoll) => {
                ContractError::pre_roll_limit(&format!("items[{index}].cycle"))
            }
            (CycleOperation::Unphase, ItemFault::BeforeOrigin) => {
                ContractError::cycle_before_origin(&format!("items[{index}].cycle"))
            }
            (CycleOperation::Unphase, ItemFault::OffsetBar) => {
                ContractError::cycle_bar_limit(&format!("items[{index}].cycle"))
            }
            (CycleOperation::Unphase, ItemFault::Exact(ExactError::Overflow)) => {
                ContractError::unrepresentable_at(&format!("items[{index}]"))
            }
            (CycleOperation::Coincidence, ItemFault::OffsetBar) => {
                ContractError::coincidence_point_bar_limit()
            }
            (CycleOperation::Coincidence, ItemFault::Exact(ExactError::Overflow)) => {
                ContractError::unrepresentable_at("count")
            }
            _ => ContractError::engine_failure(),
        },
        CycleError::UnavailableEntries => ContractError::unavailable_entries(),
        CycleError::Anchor(_) | CycleError::Summary(_) => ContractError::engine_failure(),
    }
}

/// Maps a failed window to the contract's error: past the endpoint is
/// `limit-exceeded` (`bar-number`) at `window.endFrameExclusive`, more than
/// 200,000 positions is `limit-exceeded` (`positions`), an output beyond
/// `2^127 - 1` is `unrepresentable-value`, and any other fault cannot be caused
/// by a validated request.
fn map_window_error(error: WindowError) -> ContractError {
    match error {
        WindowError::PreRoll => ContractError::pre_roll_limit("window.firstFrame"),
        WindowError::Endpoint => ContractError::window_endpoint_limit(),
        WindowError::TooManyPositions => ContractError::window_positions_limit(),
        WindowError::UnavailableEntries => ContractError::unavailable_entries(),
        WindowError::Exact(exact) => map_exact_error(exact),
    }
}

/// The window of a result, as the request gave it, with its frame count.
fn window_bounds(window: (i128, i128)) -> wire::WindowBounds {
    wire::WindowBounds {
        first_frame: window.0.to_string(),
        end_frame_exclusive: window.1.to_string(),
        frame_count: window.1.saturating_sub(window.0).to_string(),
    }
}

fn window_text(version: &str, window: (i128, i128), answered: &Window) -> WindowResult {
    WindowResult {
        version: version.to_owned(),
        window: window_bounds(window),
        positions: answered.positions().iter().map(resolved_position).collect(),
        unavailable_spans: unavailable_text(answered.unavailable_spans()),
    }
}

fn count_text(version: &str, window: (i128, i128), counted: &Counted) -> CountResult {
    CountResult {
        version: version.to_owned(),
        window: window_bounds(window),
        count: counted.count().to_string(),
        unavailable_spans: unavailable_text(counted.unavailable_spans()),
    }
}

/// The cycle summary a result carries in the supported cases: `cycleFrames`, and
/// its denominator and numerator as `loopCycles` and `loopFrames`.
fn summary_text(
    frames: Option<ExactFraction>,
) -> (Option<wire::Fraction>, Option<String>, Option<String>) {
    match frames {
        Some(frames) => (
            Some(fraction_text(frames)),
            Some(frames.denominator().to_string()),
            Some(frames.numerator().to_string()),
        ),
        None => (None, None, None),
    }
}

fn phase_text(version: &str, phased: &Phased) -> PhaseResult {
    let (cycle_frames, loop_cycles, loop_frames) = summary_text(phased.cycle_frames());
    PhaseResult {
        version: version.to_owned(),
        cycle_frames,
        loop_cycles,
        loop_frames,
        points: phased
            .points()
            .iter()
            .map(|point| wire::PhasePoint {
                coordinate: wire::MusicalCoordinate {
                    bar: point.coordinate().bar(),
                    span: u64::from(point.coordinate().span()),
                    fraction: fraction_text(point.coordinate().fraction()),
                },
                cycle: point.cycle().numerator().to_string(),
                phase: fraction_text(point.phase()),
            })
            .collect(),
    }
}

fn unphase_text(version: &str, unphased: &Unphased) -> UnphaseResult {
    let (cycle_frames, loop_cycles, loop_frames) = summary_text(unphased.cycle_frames());
    UnphaseResult {
        version: version.to_owned(),
        cycle_frames,
        loop_cycles,
        loop_frames,
        points: unphased.points().iter().map(resolved_position).collect(),
        unavailable_spans: unavailable_text(unphased.unavailable_spans()),
    }
}

fn coincidence_text(version: &str, answered: &Coincidences) -> CoincidenceResult {
    CoincidenceResult {
        version: version.to_owned(),
        period_frames: answered.period_frames().map(fraction_text),
        period_seconds: answered.period_seconds().map(fraction_text),
        period_spans: answered.period_spans().map(fraction_text),
        period_bars: answered.period_bars().map(fraction_text),
        period_whole_notes: answered.period_whole_notes().map(fraction_text),
        points: answered.points().iter().map(resolved_position).collect(),
        unavailable_spans: unavailable_text(answered.unavailable_spans()),
    }
}

/// Checks the count of a list as supplied, before any entry: `points` of `phase`
/// and `items` of `unphase` are bounded by `points-per-request`.
fn check_entries(count: usize, field: &str) -> Result<(), ContractError> {
    if count > limits::POINTS_PER_REQUEST {
        return Err(if field == "points" {
            ContractError::points_per_request()
        } else {
            ContractError::entries_per_request(field)
        });
    }
    Ok(())
}

/// Answers a `window` request in its decoded form: the version, the timeline
/// fields in their fixed order, then `window` (each frame within `2^127 - 1`,
/// then the end at or after the first frame), `divisions`, `assign` and
/// `frameRounding`, then the derived values: the end against the endpoint of the
/// timeline (`ceil(L)` for `time`, `ceil(L + 1/2)` for `nearest-frame`), then the
/// size of the window against 200,000 positions, which is decided from a count
/// before any position is built.
///
/// # Errors
/// One [`ContractError`]: the first problem found. A window past the endpoint is
/// `limit-exceeded` (`bar-number`) at `window.endFrameExclusive`; one of more than
/// 200,000 positions is `limit-exceeded` (`positions`) with a suggestion that
/// names a shorter window, fewer divisions and the `count` operation. Nothing is
/// returned for a refused window.
pub fn answer_window(request: &WindowRequest) -> Result<WindowResult, ContractError> {
    answer_gated(&request.version, Operation::Window, || {
        gate_changes(&request.version, &request.changes, Operation::Window)?;
        gate_window(request.version.position_domain(), &request.window)?;
        let timeline = validate_timeline(
            &request.version,
            &request.tempo,
            &request.meter,
            &request.beat_grouping,
            &request.sample_rate,
        )?;
        let built = timeline.map(&request.version, &request.changes)?;
        let window = validate_window(&request.window)?;
        let divisions = validate_divisions(&request.divisions, timeline.meter_numerator)?;
        let assignment = validate_assign(request.assign.as_deref())?;
        let rounding = validate_rounding(request.frame_rounding.as_deref())?;
        // The nearest frame is always visible when it decides the assignment.
        let rounding = if assignment == Assignment::NearestFrame {
            FrameRounding::Nearest
        } else {
            rounding
        };
        let max_positions = u64::try_from(limits::POSITIONS).unwrap_or(u64::MAX);
        let answered = window_positions(
            &built,
            window,
            &divisions,
            assignment,
            rounding,
            (bar_bounds(&request.version), max_positions),
        )
        .map_err(map_window_error)?;
        Ok(window_text(request.version.as_str(), window, &answered))
    })
}

/// Answers a `count` request in its decoded form: the checks of
/// [`answer_window`] without `frameRounding`, and no `positions` limit: the count
/// is available above the 200,000 positions a window may hold.
///
/// # Errors
/// One [`ContractError`], as for [`answer_window`] except the size.
pub fn answer_count(request: &CountRequest) -> Result<CountResult, ContractError> {
    answer_gated(&request.version, Operation::Count, || {
        gate_changes(&request.version, &request.changes, Operation::Count)?;
        gate_window(request.version.position_domain(), &request.window)?;
        let timeline = validate_timeline(
            &request.version,
            &request.tempo,
            &request.meter,
            &request.beat_grouping,
            &request.sample_rate,
        )?;
        let built = timeline.map(&request.version, &request.changes)?;
        let window = validate_window(&request.window)?;
        let divisions = validate_divisions(&request.divisions, timeline.meter_numerator)?;
        let assignment = validate_assign(request.assign.as_deref())?;
        let counted = count_ticks(
            &built,
            window,
            &divisions,
            assignment,
            bar_bounds(&request.version),
        )
        .map_err(map_window_error)?;
        Ok(count_text(request.version.as_str(), window, &counted))
    })
}

/// Answers a `phase` request in its decoded form: the version, the timeline
/// fields in their fixed order, then the count of `points` (as supplied, before
/// any entry), `cycleLength`, `anchor` and each point in order, then the derived
/// values: the anchor's bar, the cycle summary (the supported cases only), then
/// each point's bar and required outputs, in order.
///
/// # Errors
/// One [`ContractError`]: the first problem found. A point's own error names the
/// field (`points[1].coordinate.span`); an instant in a bar above 1,010,000 is
/// `limit-exceeded` (`bar-number`) at the instant, and a required output beyond
/// `2^127 - 1` is `unrepresentable-value` at `points[i]`. Nothing is returned for
/// any point (decision D5).
pub fn answer_phase(request: &PhaseRequest) -> Result<PhaseResult, ContractError> {
    answer_gated(&request.version, Operation::Phase, || {
        gate_changes(&request.version, &request.changes, Operation::Phase)?;
        let domain = request.version.position_domain();
        if let Some(anchor) = &request.anchor {
            gate_instant(domain, anchor, "anchor")?;
        }
        for (index, point) in request.points.iter().enumerate() {
            gate_instant(domain, point, &format!("points[{index}]"))?;
        }
        let timeline = validate_timeline(
            &request.version,
            &request.tempo,
            &request.meter,
            &request.beat_grouping,
            &request.sample_rate,
        )?;
        let built = timeline.map(&request.version, &request.changes)?;
        check_entries(request.points.len(), "points")?;
        let cycle = validate_cycle_length("cycleLength", &request.cycle_length)?;
        let anchor = validate_anchor(
            request.anchor.as_ref(),
            &built,
            request.version.position_domain(),
        )?;
        let points = validate_instants(&request.points, &built, request.version.position_domain())?;
        let phased = phase_points(
            &built,
            cycle,
            &anchor,
            &points,
            bar_bounds(&request.version),
        )
        .map_err(|error| map_cycle_error(error, CycleOperation::Phase))?;
        Ok(phase_text(request.version.as_str(), &phased))
    })
}

/// Answers an `unphase` request in its decoded form: the checks of
/// [`answer_phase`] for `cycleLength` and `anchor`, then `items` (the count first,
/// then each entry's cycle index and phase), `divisions` and `frameRounding`, then
/// the derived values item by item in request order.
///
/// # Errors
/// One [`ContractError`], as for [`answer_phase`]. A phase of 1 or more is
/// `allowed-range` at `items[i].phase`; a position before the start of bar 1 is
/// `before-origin` and one in a bar above 1,010,000 `bar-number`, both at
/// `items[i].cycle`; an output beyond `2^127 - 1` is `unrepresentable-value` at
/// `items[i]`.
pub fn answer_unphase(request: &UnphaseRequest) -> Result<UnphaseResult, ContractError> {
    answer_gated(&request.version, Operation::Unphase, || {
        gate_changes(&request.version, &request.changes, Operation::Unphase)?;
        if let Some(anchor) = &request.anchor {
            gate_instant(request.version.position_domain(), anchor, "anchor")?;
        }
        let timeline = validate_timeline(
            &request.version,
            &request.tempo,
            &request.meter,
            &request.beat_grouping,
            &request.sample_rate,
        )?;
        let built = timeline.map(&request.version, &request.changes)?;
        check_entries(request.items.len(), "items")?;
        let cycle = validate_cycle_length("cycleLength", &request.cycle_length)?;
        let anchor = validate_anchor(
            request.anchor.as_ref(),
            &built,
            request.version.position_domain(),
        )?;
        let items = validate_unphase_items(&request.items)?;
        let divisions = validate_divisions(&request.divisions, timeline.meter_numerator)?;
        let rounding = validate_rounding(request.frame_rounding.as_deref())?;
        let unphased = unphase_items(
            &built,
            cycle,
            &anchor,
            &items,
            (&divisions, rounding),
            bar_bounds(&request.version),
        )
        .map_err(|error| map_cycle_error(error, CycleOperation::Unphase))?;
        Ok(unphase_text(request.version.as_str(), &unphased))
    })
}

/// Answers a `coincidence` request in its decoded form: the version, the timeline
/// fields in their fixed order, then the counts (`cycleLengths` empty or above 16,
/// then `count`), each cycle length in order, **`unit-mix`**, then `anchor`,
/// `divisions` and `frameRounding`, then the derived values: the anchor's bar, the
/// period, then each point in order.
///
/// `unit-mix` (spans mixed with another unit when the beat spans are not all
/// equal) is a whole-list property of `cycleLengths` that needs the meter, so the
/// engine raises it: after every entry has passed its own checks (an entry that is
/// itself invalid is reported first, wherever it is) and before the anchor and the
/// other fields are looked at, at the first entry whose kind differs from the
/// first entry's. The contract's check order does not place it against the other
/// value checks; this is the position that follows the field table (it is the
/// last check on `cycleLengths`) and that every committed raw case needs.
///
/// # Errors
/// One [`ContractError`], as for [`answer_phase`]. A period beyond `2^127 - 1` is
/// `unrepresentable-value` at `cycleLengths`; a point in a bar above 1,010,000 is
/// `limit-exceeded` (`bar-number`) at `count`, and a point output beyond
/// `2^127 - 1` is `unrepresentable-value` at `count`. Nothing is returned for any
/// point.
pub fn answer_coincidence(
    request: &CoincidenceRequest,
) -> Result<CoincidenceResult, ContractError> {
    answer_gated(&request.version, Operation::Coincidence, || {
        gate_changes(&request.version, &request.changes, Operation::Coincidence)?;
        if let Some(anchor) = &request.anchor {
            gate_instant(request.version.position_domain(), anchor, "anchor")?;
        }
        let timeline = validate_timeline(
            &request.version,
            &request.tempo,
            &request.meter,
            &request.beat_grouping,
            &request.sample_rate,
        )?;
        let built = timeline.map(&request.version, &request.changes)?;
        // The counts first: the list, then `count`.
        if request.cycle_lengths.is_empty() {
            return Err(ContractError::cycle_lengths_empty());
        }
        if request.cycle_lengths.len() > limits::CYCLES_PER_REQUEST {
            return Err(ContractError::cycles_per_request());
        }
        let count = validate_coincidence_count(request.count.as_ref())?;
        // Then each entry in order, then the one property of the whole list.
        let cycles = request
            .cycle_lengths
            .iter()
            .enumerate()
            .map(|(index, cycle)| validate_cycle_length(&format!("cycleLengths[{index}]"), cycle))
            .collect::<Result<Vec<_>, _>>()?;
        let mixed = if built.has_changes() {
            class_mix_at(&cycles)
        } else {
            let equal_spans = timeline
                .beat_grouping
                .first()
                .is_none_or(|first| timeline.beat_grouping.iter().all(|entry| entry == first));
            unit_mix_at(equal_spans, &cycles)
        };
        if let Some(index) = mixed {
            let path = format!("cycleLengths[{index}].unit");
            return Err(if built.has_changes() {
                ContractError::unit_mix_with_changes(&path)
            } else {
                ContractError::unit_mix(&path)
            });
        }
        let anchor = validate_anchor(
            request.anchor.as_ref(),
            &built,
            request.version.position_domain(),
        )?;
        let divisions = validate_divisions(&request.divisions, timeline.meter_numerator)?;
        let rounding = validate_rounding(request.frame_rounding.as_deref())?;
        let answered = coincidences(
            &built,
            &cycles,
            &anchor,
            count,
            (&divisions, rounding),
            bar_bounds(&request.version),
        )
        .map_err(|error| map_cycle_error(error, CycleOperation::Coincidence))?;
        Ok(coincidence_text(request.version.as_str(), &answered))
    })
}

// ---------------------------------------------------------------------------
// Contract 0.8: pulse trains (`pulses`, `pulse-count`)
// ---------------------------------------------------------------------------

/// A `pulses` request in the Rust caller's form (contract 0.8): the timeline
/// fields of [`TypedGridRequest`], the cycle length, the anchor, the window, how a
/// pulse is assigned to the window and the rounding. It means exactly what the wire
/// request means and is checked by the same code. The operation exists from `"0.8"`
/// only: an earlier version refuses it as a request of that version that names it
/// is. Every field must be given: the typed request has no default, so the anchor is
/// written (the origin is bar 1, span 1, fraction 0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedPulsesRequest {
    /// The contract version the request names (`0.8`).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
    /// Frames a second: 1 to 1,000,000.
    pub sample_rate: u64,
    /// The timeline changes (contract 0.7); empty for none.
    pub changes: Vec<TypedChange>,
    /// The step between two pulses.
    pub cycle_length: TypedCycleLength,
    /// Where pulse 0 lies.
    pub anchor: TypedInstant,
    /// The half-open range of whole frames.
    pub window: TypedWindow,
    /// How a pulse is assigned to the window.
    pub assign: Assign,
    /// Whether every pulse carries the nearest whole frame.
    pub frame_rounding: FrameRounding,
}

/// A `pulse-count` request in the Rust caller's form (contract 0.8): a
/// [`TypedPulsesRequest`] without the rounding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedPulseCountRequest {
    /// The contract version the request names (`0.8`).
    pub version: String,
    /// The tempo.
    pub tempo: TypedTempo,
    /// The meter.
    pub meter: TypedMeter,
    /// The beat grouping, in notes of the meter's denominator.
    pub beat_grouping: Vec<u64>,
    /// Frames a second: 1 to 1,000,000.
    pub sample_rate: u64,
    /// The timeline changes (contract 0.7); empty for none.
    pub changes: Vec<TypedChange>,
    /// The step between two pulses.
    pub cycle_length: TypedCycleLength,
    /// Where pulse 0 lies.
    pub anchor: TypedInstant,
    /// The half-open range of whole frames.
    pub window: TypedWindow,
    /// How a pulse is assigned to the window.
    pub assign: Assign,
}

impl TypedPulsesRequest {
    /// The one conversion into the internal form: the version first, then each
    /// part in its wire form.
    fn to_request(&self) -> Result<PulsesRequest, ContractError> {
        Ok(PulsesRequest {
            version: typed_version(&self.version)?,
            changes: wire_changes(&self.changes),
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            window: typed_window(self.window)?,
            cycle_length: typed_cycle_length(self.cycle_length)?,
            anchor: Some(typed_instant(self.anchor)?),
            assign: Some(self.assign.as_str().to_owned()),
            frame_rounding: wire_rounding(self.frame_rounding),
        })
    }
}

impl TypedPulseCountRequest {
    /// The one conversion into the internal form.
    fn to_request(&self) -> Result<PulseCountRequest, ContractError> {
        Ok(PulseCountRequest {
            version: typed_version(&self.version)?,
            changes: wire_changes(&self.changes),
            tempo: wire_tempo(&self.tempo),
            meter: wire_meter(self.meter),
            beat_grouping: wire_numbers(&self.beat_grouping),
            sample_rate: WholeNumber::from(self.sample_rate),
            window: typed_window(self.window)?,
            cycle_length: typed_cycle_length(self.cycle_length)?,
            anchor: Some(typed_instant(self.anchor)?),
            assign: Some(self.assign.as_str().to_owned()),
        })
    }
}

/// The fields the two pulse operations share, borrowed from either request.
struct PulseFields<'a> {
    version: &'a ContractVersion,
    changes: &'a [TimelineChange],
    tempo: &'a Tempo,
    meter: &'a Meter,
    beat_grouping: &'a [WholeNumber],
    sample_rate: &'a WholeNumber,
    window: &'a WindowSpec,
    cycle_length: &'a CycleLengthInput,
    anchor: Option<&'a InstantInput>,
    assign: Option<&'a str>,
    frame_rounding: Option<&'a str>,
}

/// A pulse request whose every field passed its check.
struct ValidPulses {
    map: TimelineMap,
    window: (i128, i128),
    cycle: CycleLength,
    anchor: Instant,
    choices: (Assignment, FrameRounding),
}

/// The value checks of `pulses` and `pulse-count`, in the order of contract 0.8
/// (section 7, step 6): the position gates of a version that reads no position
/// before bar 1, the timeline fields, `changes`, then `window`, `cycleLength`,
/// `anchor` (a coordinate's bar limits first), `assign` and `frameRounding`. One
/// function for the decoded and the typed path alike.
fn validate_pulses(
    fields: &PulseFields<'_>,
    operation: Operation,
) -> Result<ValidPulses, ContractError> {
    gate_changes(fields.version, fields.changes, operation)?;
    let domain = fields.version.position_domain();
    gate_window(domain, fields.window)?;
    if let Some(anchor) = fields.anchor {
        gate_instant(domain, anchor, "anchor")?;
    }
    let timeline = validate_timeline(
        fields.version,
        fields.tempo,
        fields.meter,
        fields.beat_grouping,
        fields.sample_rate,
    )?;
    let map = timeline.map(fields.version, fields.changes)?;
    let window = validate_window(fields.window)?;
    let cycle = validate_cycle_length("cycleLength", fields.cycle_length)?;
    let anchor = validate_anchor(fields.anchor, &map, domain)?;
    let assignment = validate_assign(fields.assign)?;
    let rounding = validate_rounding(fields.frame_rounding)?;
    // The nearest frame is always visible when it decides the assignment.
    let rounding = if assignment == Assignment::NearestFrame {
        FrameRounding::Nearest
    } else {
        rounding
    };
    Ok(ValidPulses {
        map,
        window,
        cycle,
        anchor,
        choices: (assignment, rounding),
    })
}

/// Maps a failed pulse request to the contract's error: an anchor in a bar
/// outside the range is `limit-exceeded` (`bar-number` or `pre-roll-bars`) at
/// `anchor`, an anchor time beyond `2^127 - 1` is `unrepresentable-value` at
/// `anchor`, a window start or end outside the timeline is the window's own
/// limit, and a count or a pulse beyond `2^127 - 1` is `unrepresentable-value` at
/// `window`.
fn map_pulse_error(error: PulseError) -> ContractError {
    match error {
        PulseError::Anchor(ItemFault::LocatedBar) => ContractError::located_bar_limit("anchor"),
        PulseError::Anchor(ItemFault::PreRoll) => ContractError::pre_roll_limit("anchor"),
        PulseError::Anchor(ItemFault::Exact(ExactError::Overflow)) => {
            ContractError::unrepresentable_at("anchor")
        }
        PulseError::Window(window) => map_window_error(window),
        PulseError::Timeline(exact) => map_exact_error(exact),
        PulseError::Output(ExactError::Overflow) => ContractError::unrepresentable_at("window"),
        PulseError::Anchor(_) | PulseError::Output(_) => ContractError::engine_failure(),
    }
}

fn pulse_text(pulse: &Pulse) -> wire::PulsePosition {
    let point = &pulse.position;
    wire::PulsePosition {
        coordinate: wire::MusicalCoordinate {
            bar: point.coordinate().bar(),
            span: u64::from(point.coordinate().span()),
            fraction: fraction_text(point.coordinate().fraction()),
        },
        time: frame_text(&point.time()),
        elapsed_seconds: fraction_text(point.elapsed_seconds()),
        frames: point.frames().iter().map(ToString::to_string).collect(),
        nearest_frame: point.nearest_frame().map(|frame| frame.to_string()),
        cycle: pulse.cycle.to_string(),
    }
}

/// Answers a typed `pulses` request: the version is checked first, then the
/// request goes through the same path as a decoded one ([`answer_pulses`]).
///
/// # Errors
/// One [`ContractError`], as for [`answer_pulses`]; a malformed version is
/// `version-format`, an unsupported one `unsupported-version`, and a version
/// before `0.8` refuses the operation.
///
/// # Examples
///
/// ```
/// use timetravel_contract::{Assign, DurationUnit};
/// use timetravel_engine::api::{
///     TypedCoordinate, TypedCycleLength, TypedFraction, TypedInstant, TypedMeter,
///     TypedPulsesRequest, TypedTempo, TypedWindow, answer_pulses_typed,
/// };
/// use timetravel_engine::generator::FrameRounding;
/// use timetravel_engine::timeline::CountedNote;
///
/// // A pulse every three eighth notes (3/8 of a whole note) at 120 quarter-note
/// // BPM, 4/4 and 48 kHz, from bar 1: the window [0, 144,000) holds the pulses at
/// // frames 0, 36,000, 72,000 and 108,000, cycles 0 to 3 (case PT1 of the design).
/// let request = TypedPulsesRequest {
///     version: "0.8".to_owned(),
///     changes: Vec::new(),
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
///     cycle_length: TypedCycleLength {
///         amount: TypedFraction {
///             numerator: 3,
///             denominator: 8,
///         },
///         unit: DurationUnit::WholeNotes,
///     },
///     anchor: TypedInstant::Coordinate(TypedCoordinate {
///         bar: 1,
///         span: 1,
///         fraction: TypedFraction {
///             numerator: 0,
///             denominator: 1,
///         },
///     }),
///     window: TypedWindow {
///         first_frame: 0,
///         end_frame_exclusive: 144_000,
///     },
///     assign: Assign::Time,
///     frame_rounding: FrameRounding::Off,
/// };
/// let Ok(result) = answer_pulses_typed(&request) else {
///     panic!("the request is valid");
/// };
/// let frames: Vec<&str> = result
///     .positions
///     .iter()
///     .map(|pulse| pulse.time.frame.as_str())
///     .collect();
/// let cycles: Vec<&str> = result.positions.iter().map(|pulse| pulse.cycle.as_str()).collect();
/// assert_eq!(frames, ["0", "36000", "72000", "108000"]);
/// assert_eq!(cycles, ["0", "1", "2", "3"]);
/// // The fourth pulse is past the bar line: bar 2, span 1, half way through it.
/// assert_eq!(result.positions[3].coordinate.bar, 2);
/// ```
pub fn answer_pulses_typed(request: &TypedPulsesRequest) -> Result<PulsesResult, ContractError> {
    answer_pulses(&request.to_request()?)
}

/// Answers a typed `pulse-count` request: the version is checked first, then the
/// request goes through the same path as a decoded one ([`answer_pulse_count`]).
///
/// # Errors
/// One [`ContractError`], as for [`answer_pulse_count`].
pub fn answer_pulse_count_typed(
    request: &TypedPulseCountRequest,
) -> Result<PulseCountResult, ContractError> {
    answer_pulse_count(&request.to_request()?)
}

/// Answers a `pulses` request in its decoded form: the version, the timeline
/// fields in their fixed order, `changes`, then `window`, `cycleLength`, `anchor`,
/// `assign` and `frameRounding`, then the derived values: the anchor's bar (a frame
/// or seconds anchor), the window's start and end against the timeline, the count
/// (beyond `2^127 - 1` is `unrepresentable-value` at `window`), the count against
/// 10,000 (`limit-exceeded`, limit `pulses`, no field) and each pulse in ascending
/// order.
///
/// # Errors
/// One [`ContractError`]: the first problem found. Nothing is returned for a
/// refused request, and no partial list is.
pub fn answer_pulses(request: &PulsesRequest) -> Result<PulsesResult, ContractError> {
    answer_gated(&request.version, Operation::Pulses, || {
        let valid = validate_pulses(
            &PulseFields {
                version: &request.version,
                changes: &request.changes,
                tempo: &request.tempo,
                meter: &request.meter,
                beat_grouping: &request.beat_grouping,
                sample_rate: &request.sample_rate,
                window: &request.window,
                cycle_length: &request.cycle_length,
                anchor: request.anchor.as_ref(),
                assign: request.assign.as_deref(),
                frame_rounding: request.frame_rounding.as_deref(),
            },
            Operation::Pulses,
        )?;
        let found = lattice(
            &valid.map,
            valid.cycle,
            &valid.anchor,
            valid.window,
            valid.choices,
            bar_bounds(&request.version),
        )
        .map_err(map_pulse_error)?;
        let count = found.count();
        if count > limits::PULSES as u128 {
            return Err(ContractError::pulses_limit(&count.to_string()));
        }
        let pulses = found.pulses().map_err(map_pulse_error)?;
        Ok(PulsesResult {
            version: request.version.as_str().to_owned(),
            window: window_bounds(valid.window),
            positions: pulses.iter().map(pulse_text).collect(),
        })
    })
}

/// Answers a `pulse-count` request in its decoded form: the checks of
/// [`answer_pulses`] without `frameRounding` and without the 10,000 limit: the
/// count is a canonical decimal string up to `2^127 - 1`, and nothing is built.
///
/// # Errors
/// One [`ContractError`], as for [`answer_pulses`] except the limit and the
/// pulses.
pub fn answer_pulse_count(request: &PulseCountRequest) -> Result<PulseCountResult, ContractError> {
    answer_gated(&request.version, Operation::PulseCount, || {
        let valid = validate_pulses(
            &PulseFields {
                version: &request.version,
                changes: &request.changes,
                tempo: &request.tempo,
                meter: &request.meter,
                beat_grouping: &request.beat_grouping,
                sample_rate: &request.sample_rate,
                window: &request.window,
                cycle_length: &request.cycle_length,
                anchor: request.anchor.as_ref(),
                assign: request.assign.as_deref(),
                frame_rounding: None,
            },
            Operation::PulseCount,
        )?;
        let found = lattice(
            &valid.map,
            valid.cycle,
            &valid.anchor,
            valid.window,
            valid.choices,
            bar_bounds(&request.version),
        )
        .map_err(map_pulse_error)?;
        Ok(PulseCountResult {
            version: request.version.as_str().to_owned(),
            window: window_bounds(valid.window),
            count: found.count().to_string(),
        })
    })
}
