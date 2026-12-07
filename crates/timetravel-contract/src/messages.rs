//! The fixed wording and constructors of every error the engine can produce
//! (BR6.1 in U1, BR6.3 in U2).
//!
//! Every error carries a plain-language message, shown first, and its stable
//! code, shown second. The message for a wrong type names the expected type and
//! the type that was sent, never the value itself. The wording of a field
//! error uses the label of the request path (`Tempo value`, `Meter numerator`,
//! `Beat grouping[1]`, `Divisions[2]`) so each text is one-to-one with the
//! contract's examples.

use crate::error::{ContractError, ErrorBody, ErrorCode, Limit};
use crate::limits;
use crate::request::Operation;
use crate::version::{CURRENT_VERSION, ContractVersion, SUPPORTED_VERSIONS};

/// What a field was expected to be, in the words of the `wrong-type` message.
#[derive(Debug, Clone, Copy)]
pub enum Expected {
    WholeNumber,
    Text,
    TrueOrFalse,
    List,
    Object,
}

impl Expected {
    const fn phrase(self) -> &'static str {
        match self {
            Self::WholeNumber => "a whole number",
            Self::Text => "text",
            Self::TrueOrFalse => "true or false",
            Self::List => "a list",
            Self::Object => "an object",
        }
    }
}

/// The JSON type that was sent, in the words of the `wrong-type` message.
#[derive(Debug, Clone, Copy)]
pub enum ValueKind {
    Number,
    Text,
    TrueOrFalse,
    List,
    Object,
    Nothing,
}

impl ValueKind {
    const fn phrase(self) -> &'static str {
        match self {
            Self::Number => "a number",
            Self::Text => "text",
            Self::TrueOrFalse => "true or false",
            Self::List => "a list",
            Self::Object => "an object",
            Self::Nothing => "nothing",
        }
    }
}

/// The human name of a request path, capitalized, with any index kept
/// (`beatGrouping[1]` is `Beat grouping[1]`). A path inside an entry of `points`,
/// `times` or `items` names the entry first and then the parts, as words:
/// `points[0].fraction.numerator` is `Points[0] fraction numerator`, and
/// `items[0].by.amount.numerator` is `Items[0] amount numerator` (`by` only
/// holds the amount and the unit, so it is left out when a part follows it).
fn display_name(path: &str) -> String {
    for (prefix, label) in [("points", "Points"), ("times", "Times"), ("items", "Items")] {
        let Some((index, tail)) = path
            .strip_prefix(prefix)
            .and_then(|rest| rest.strip_prefix('['))
            .and_then(|rest| rest.split_once(']'))
        else {
            continue;
        };
        let mut words: Vec<&str> = tail.split('.').filter(|word| !word.is_empty()).collect();
        if prefix == "items" && words.len() > 1 && words.first() == Some(&"by") {
            words.remove(0);
        }
        let entry = format!("{label}[{index}]");
        return if words.is_empty() {
            entry
        } else {
            format!("{entry} {}", words.join(" "))
        };
    }
    let (base, index) = match path.find('[') {
        Some(at) => path.split_at(at),
        None => (path, ""),
    };
    let name = match base {
        "version" => "Version",
        "operation" => "Operation",
        "tempo" => "Tempo",
        "tempo.value" => "Tempo value",
        "tempo.note" => "Tempo note",
        "tempo.dotted" => "Tempo dotted",
        "meter" => "Meter",
        "meter.numerator" => "Meter numerator",
        "meter.denominator" => "Meter denominator",
        "beatGrouping" => "Beat grouping",
        "sampleRate" => "Sample rate",
        "startBar" => "Start bar",
        "barCount" => "Bar count",
        "divisions" => "Divisions",
        "points" => "Points",
        "times" => "Times",
        "items" => "Items",
        "sampleRates" => "Sample rates",
        "frameRounding" => "Frame rounding",
        other => other,
    };
    format!("{name}{index}")
}

/// The name of the entry a path is in, such as `Items[0]` for
/// `items[0].by`; the whole path when it is not inside an entry.
fn entry_label(path: &str) -> String {
    display_name(path.split_inclusive(']').next().unwrap_or(path))
}

/// Whether `text` is one or more ASCII digits: an entry index such as `12`.
fn is_index(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// The names of `operations` as the allowed-value message lists them:
/// `grid, resolve or reexpress`.
fn operation_names(operations: &[Operation]) -> String {
    let names: Vec<&str> = operations
        .iter()
        .map(|operation| operation.as_str())
        .collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        Some((last, _)) => (*last).to_owned(),
        None => String::new(),
    }
}

/// **Internal**: these constructor functions are not part of the consumer API.
/// TimeTravel builds its own errors with them, and they may change without
/// notice.
impl ContractError {
    fn body(code: ErrorCode, message: impl Into<String>) -> ErrorBody {
        ErrorBody {
            version: CURRENT_VERSION.to_owned(),
            requested_version: None,
            code,
            field: None,
            rule: None,
            limit: None,
            message: message.into(),
            suggestion: None,
            supported_versions: None,
        }
    }

    fn rule_body(code: ErrorCode, rule: &str, message: impl Into<String>) -> ErrorBody {
        ErrorBody {
            rule: Some(rule.to_owned()),
            ..Self::body(code, message)
        }
    }

    fn field_body(field: &str, rule: &str, message: impl Into<String>) -> ErrorBody {
        ErrorBody {
            field: Some(field.to_owned()),
            ..Self::rule_body(ErrorCode::InvalidField, rule, message)
        }
    }

    fn with_rule(code: ErrorCode, rule: &str, message: impl Into<String>) -> Self {
        Self::rule_body(code, rule, message).into()
    }

    fn field_rule(field: &str, rule: &str, message: impl Into<String>) -> Self {
        Self::field_body(field, rule, message).into()
    }

    fn limit_exceeded_body(
        field: Option<&str>,
        name: &str,
        value: &str,
        message: &str,
    ) -> ErrorBody {
        ErrorBody {
            field: field.map(str::to_owned),
            limit: Some(Limit {
                name: name.to_owned(),
                value: value.to_owned(),
            }),
            ..Self::body(ErrorCode::LimitExceeded, message)
        }
    }

    fn limit_exceeded(field: Option<&str>, name: &str, value: &str, message: &str) -> Self {
        Self::limit_exceeded_body(field, name, value, message).into()
    }

    /// The encoded request is larger than 1,048,576 bytes (BR1.1).
    #[must_use]
    pub fn request_bytes() -> Self {
        Self::limit_exceeded(
            None,
            "request-bytes",
            &limits::REQUEST_BYTES.to_string(),
            &format!(
                "The request is larger than the limit of {} bytes.",
                limits::REQUEST_BYTES
            ),
        )
    }

    /// The document is valid JSON but nests objects and arrays more than 64
    /// levels deep (the root object is level 1; see
    /// [`limits::JSON_NESTING_DEPTH`]).
    #[must_use]
    pub fn json_nesting_depth() -> Self {
        Self::limit_exceeded(
            None,
            "json-nesting-depth",
            &limits::JSON_NESTING_DEPTH.to_string(),
            &format!(
                "The request is nested more than {} levels deep.",
                limits::JSON_NESTING_DEPTH
            ),
        )
    }

    /// No bytes were supplied.
    #[must_use]
    pub fn empty_input() -> Self {
        Self::with_rule(
            ErrorCode::MalformedRequest,
            "empty-input",
            "The request is empty. Send one JSON request.",
        )
    }

    /// The bytes are not valid UTF-8.
    #[must_use]
    pub fn not_utf8() -> Self {
        Self::with_rule(
            ErrorCode::MalformedRequest,
            "not-utf-8",
            "The request is not valid UTF-8 text.",
        )
    }

    /// The text is not one valid JSON document.
    #[must_use]
    pub fn not_json() -> Self {
        Self::with_rule(
            ErrorCode::MalformedRequest,
            "not-json",
            "The request is not valid JSON.",
        )
    }

    /// An object in the document repeats `key`.
    #[must_use]
    pub fn duplicate_key(key: &str) -> Self {
        Self::with_rule(
            ErrorCode::MalformedRequest,
            "duplicate-key",
            format!("The request repeats the key {key}."),
        )
    }

    /// The root value is not an object.
    #[must_use]
    pub fn not_an_object() -> Self {
        Self::with_rule(
            ErrorCode::MalformedRequest,
            "not-an-object",
            "The request must be one JSON object.",
        )
    }

    /// The command line tool was started with an argument (BR1.2). Only the
    /// tool returns it, before any request exists. The message shows the
    /// invocation and never repeats the argument.
    #[must_use]
    pub fn unexpected_argument() -> Self {
        Self::with_rule(
            ErrorCode::MalformedRequest,
            "unexpected-argument",
            "The tool takes no arguments. Send the request on standard input: timetravel < request.json",
        )
    }

    /// A required field is missing; `path` is the field's request path. A
    /// missing `by` of an `offset` item (`items[2].by`) has its own wording.
    #[must_use]
    pub fn required(path: &str) -> Self {
        let missing_by = path
            .strip_prefix("items[")
            .and_then(|rest| rest.strip_suffix("].by"))
            .filter(|index| is_index(index));
        match missing_by {
            Some(index) => {
                Self::field_rule(path, "required", format!("Items[{index}] is missing by."))
            }
            None => Self::field_rule(path, "required", format!("The request has no {path}.")),
        }
    }

    /// A value has the wrong JSON type.
    #[must_use]
    pub(crate) fn wrong_type(path: &str, expected: Expected, sent: ValueKind) -> Self {
        Self::field_rule(
            path,
            "wrong-type",
            format!(
                "{} must be {}, not {}.",
                display_name(path),
                expected.phrase(),
                sent.phrase()
            ),
        )
    }

    /// The version does not define this field; `path` is its own path. This is
    /// the 0.1 wording, also used for a 0.2 `grid` request.
    #[must_use]
    pub fn unknown_field(path: &str) -> Self {
        Self::field_rule(
            path,
            "unknown-field",
            format!("The request has a field this version does not define: {path}."),
        )
    }

    /// A 0.2 request's operation does not define this field; `path` is its own
    /// path. `resolve` and `reexpress` name the operation in the message; for
    /// `grid` it is [`ContractError::unknown_field`], the 0.1 wording.
    #[must_use]
    pub fn unknown_field_for(operation: Operation, path: &str) -> Self {
        match operation {
            Operation::Grid => Self::unknown_field(path),
            other => Self::field_rule(
                path,
                "unknown-field",
                format!(
                    "The request has a field the {} operation does not define: {path}.",
                    other.as_str()
                ),
            ),
        }
    }

    /// `operation` is text but not one of the three operations of a `0.2`
    /// request (`grid`, `resolve` or `reexpress`), the wording a `0.2` request
    /// keeps (step 3b). The grid-only entry `decode_request` also returns it
    /// for a `0.2` request that names another operation. For the set of another
    /// version, see [`ContractError::operation_allowed_value_in`].
    #[must_use]
    pub fn operation_allowed_value() -> Self {
        Self::allowed_value("operation")
    }

    /// `operation` is text but not one of the operations the request's version
    /// defines (step 3b): the message names that version's own set, so a `0.2`
    /// request keeps "grid, resolve or reexpress" and a `0.3` request gets
    /// "grid, resolve, reexpress, locate or offset".
    #[must_use]
    pub fn operation_allowed_value_in(version: &ContractVersion) -> Self {
        let operations = version.operations();
        if operations.is_empty() {
            return Self::operation_allowed_value();
        }
        Self::field_rule(
            "operation",
            "allowed-value",
            format!("Operation must be one of {}.", operation_names(operations)),
        )
    }

    /// An exact integer of a 0.2 request is not canonical decimal text (digits
    /// only, no sign, no leading zeros, `0` for zero); `path` is its own path,
    /// such as `points[0].fraction.numerator`.
    #[must_use]
    pub fn decimal_text(path: &str) -> Self {
        Self::field_rule(
            path,
            "decimal-text",
            format!(
                "{} must be written as digits with no sign and no leading zeros, such as 3 or 0.",
                display_name(path)
            ),
        )
    }

    /// The signed numerator of a 0.3 duration (`items[0].by.amount.numerator`)
    /// is not canonical signed decimal text: digits with an optional leading
    /// minus sign, no leading zeros, `0` for zero (`-0` and `+1` are refused).
    #[must_use]
    pub fn signed_decimal_text(path: &str) -> Self {
        Self::field_rule(
            path,
            "decimal-text",
            format!(
                "{} must be written as digits with an optional minus sign, no leading zeros, such as 3, 0 or -3.",
                display_name(path)
            ),
        )
    }

    /// A `reexpress` point has neither or both of `coordinate` and `frame`, or
    /// a `remainder` without `frame`; `path` is the point, such as `points[0]`.
    /// A `locate` time has neither or both of `frame` and `seconds`, or a
    /// `remainder` without `frame` (contract 0.3); `path` is `times[0]`.
    #[must_use]
    pub fn item_form(path: &str) -> Self {
        let message = if path.starts_with("times[") {
            format!(
                "{} must use one form: a frame with an optional remainder, or seconds.",
                display_name(path)
            )
        } else {
            format!(
                "{} must have exactly one of coordinate and frame.",
                display_name(path)
            )
        };
        Self::field_rule(path, "item-form", message)
    }

    /// An integer field is spelled with a decimal point or an exponent.
    #[must_use]
    pub fn whole_number(path: &str) -> Self {
        Self::field_rule(
            path,
            "whole-number",
            format!(
                "{} must be written as a whole number, such as 48000.",
                display_name(path)
            ),
        )
    }

    /// The version is a string but not written `major.minor`.
    #[must_use]
    pub fn version_format(requested: &str) -> Self {
        ErrorBody {
            requested_version: Some(requested.to_owned()),
            ..Self::field_body(
                "version",
                "version-format",
                "The version must be written as major.minor, such as 0.1.",
            )
        }
        .into()
    }

    /// The version is well formed but not supported.
    #[must_use]
    pub fn unsupported_version(requested: &str) -> Self {
        ErrorBody {
            requested_version: Some(requested.to_owned()),
            supported_versions: Some(SUPPORTED_VERSIONS.iter().map(|v| (*v).to_owned()).collect()),
            ..Self::body(
                ErrorCode::UnsupportedVersion,
                format!(
                    "Contract version {requested} is not supported. Supported versions: {}.",
                    SUPPORTED_VERSIONS.join(", ")
                ),
            )
        }
        .into()
    }

    /// The tempo text has more than 6 digits before the decimal point (BR1.6).
    #[must_use]
    pub fn tempo_whole_digits() -> Self {
        Self::limit_exceeded(
            Some("tempo.value"),
            "tempo-whole-digits",
            &limits::TEMPO_WHOLE_DIGITS.to_string(),
            "Tempo has more than 6 digits before the decimal point.",
        )
    }

    /// The tempo text has more than 6 digits after the decimal point (BR1.6).
    #[must_use]
    pub fn tempo_decimal_digits() -> Self {
        Self::limit_exceeded(
            Some("tempo.value"),
            "tempo-decimal-digits",
            &limits::TEMPO_DECIMAL_DIGITS.to_string(),
            "Tempo has more than 6 digits after the decimal point.",
        )
    }

    /// The request lists more than 64 divisions, counted as supplied (BR1.6).
    #[must_use]
    pub fn divisions_per_request() -> Self {
        Self::limit_exceeded(
            Some("divisions"),
            "divisions-per-request",
            &limits::DIVISIONS_PER_REQUEST.to_string(),
            "The request lists more than 64 divisions.",
        )
    }

    /// The request passed the decoder but is outside the first slice (BR2.1).
    ///
    /// **Reserved.** U1 returned this for every request outside its two cases.
    /// From U2 every valid request is supported and the engine never returns
    /// it; the code and its rule stay in the vocabulary (BR1.8) so a recorded
    /// U1 answer and the wire can still carry them.
    #[must_use]
    pub fn not_yet_supported() -> Self {
        Self::with_rule(
            ErrorCode::NotYetSupported,
            "first-slice-subset",
            "This build supports only 120 quarter-note BPM, 4/4 and 48000 Hz from bar 1 with the first-slice division sets.",
        )
    }

    /// The tempo text is not digits with an optional decimal point and digits
    /// (BR1.2).
    #[must_use]
    pub fn tempo_text() -> Self {
        Self::field_rule(
            "tempo.value",
            "tempo-text",
            "Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3.",
        )
    }

    /// The tempo reads as zero (BR1.2).
    #[must_use]
    pub fn greater_than_zero() -> Self {
        Self::field_rule(
            "tempo.value",
            "greater-than-zero",
            "Tempo must be greater than zero.",
        )
    }

    /// The value at `path` is not one of the allowed words or numbers (BR1.3):
    /// `tempo.note`, `meter.denominator`, `frameRounding`, from 0.2 `operation`
    /// (judged against the 0.2 set; see
    /// [`ContractError::operation_allowed_value_in`] for another version's) and
    /// from 0.3 the unit of a duration (`items[0].by.unit`).
    #[must_use]
    pub fn allowed_value(path: &str) -> Self {
        let allowed = match path {
            "tempo.note" => "one of whole, half, quarter, eighth, sixteenth or thirty-second",
            "meter.denominator" => "one of 1, 2, 4, 8, 16 or 32",
            "frameRounding" => "nearest",
            "operation" => "one of grid, resolve or reexpress",
            _ if path.ends_with(".by.unit") => "one of frames, seconds, whole-notes, bars or spans",
            _ => "one of the allowed values",
        };
        Self::field_rule(
            path,
            "allowed-value",
            format!("{} must be {allowed}.", display_name(path)),
        )
    }

    /// The meter numerator is outside 1 to 32 (BR1.3).
    #[must_use]
    pub fn allowed_range(path: &str) -> Self {
        Self::field_rule(
            path,
            "allowed-range",
            format!("{} must be from 1 to 32.", display_name(path)),
        )
    }

    /// The beat grouping is empty or does not add up to `numerator` (BR1.4).
    #[must_use]
    pub fn grouping_sum(numerator: u64) -> Self {
        Self::field_rule(
            "beatGrouping",
            "grouping-sum",
            format!(
                "Beat grouping must add up to the meter numerator, {numerator}, with every part 1 or more."
            ),
        )
    }

    /// A whole number below 1 where 1 or more is required (BR1.4 to BR1.6);
    /// `path` is the field's request path, such as `barCount` or `divisions[2]`.
    /// An entry of the beat grouping has the contract's own wording.
    #[must_use]
    pub fn positive_whole_number(path: &str) -> Self {
        let message = if path.starts_with("beatGrouping[") {
            "Each beat grouping entry must be a whole number of 1 or more.".to_owned()
        } else {
            format!(
                "{} must be a whole number of 1 or more.",
                display_name(path)
            )
        };
        Self::field_rule(path, "positive-whole-number", message)
    }

    /// `path` is above the limit `name` of `value` (BR1.5, BR1.6).
    fn above_limit(path: &str, name: &str, value: u64) -> Self {
        Self::limit_exceeded(
            Some(path),
            name,
            &value.to_string(),
            &format!("{} is above the limit of {value}.", display_name(path)),
        )
    }

    /// The sample rate is above 1,000,000 Hz (BR1.5).
    #[must_use]
    pub fn sample_rate_limit() -> Self {
        Self::above_limit("sampleRate", "sample-rate", limits::SAMPLE_RATE)
    }

    /// The start bar is above 1,000,000 (BR1.5).
    #[must_use]
    pub fn start_bar_limit() -> Self {
        Self::above_limit("startBar", "start-bar", limits::START_BAR)
    }

    /// The bar count is above 10,000 (BR1.5).
    #[must_use]
    pub fn bar_count_limit() -> Self {
        Self::above_limit("barCount", "bar-count", limits::BAR_COUNT)
    }

    /// The division at `index` is above 1,000,000 (BR1.6).
    #[must_use]
    pub fn division_limit(index: usize) -> Self {
        Self::above_limit(&format!("divisions[{index}]"), "division", limits::DIVISION)
    }

    /// The request lists more than 10,000 points, counted as supplied (0.2).
    #[must_use]
    pub fn points_per_request() -> Self {
        Self::limit_exceeded(
            Some("points"),
            "points-per-request",
            &limits::POINTS_PER_REQUEST.to_string(),
            &format!(
                "The request lists more than {} points.",
                limits::POINTS_PER_REQUEST
            ),
        )
    }

    /// The request lists more than 8 sample rates, counted as supplied (0.2).
    #[must_use]
    pub fn sample_rates_per_request() -> Self {
        Self::limit_exceeded(
            Some("sampleRates"),
            "sample-rates-per-request",
            &limits::SAMPLE_RATES_PER_REQUEST.to_string(),
            &format!(
                "The request lists more than {} sample rates.",
                limits::SAMPLE_RATES_PER_REQUEST
            ),
        )
    }

    /// The bar at `path` (`points[0].bar` and so on) is above 1,010,000 (0.2).
    #[must_use]
    pub fn bar_number_limit(path: &str) -> Self {
        Self::above_limit(path, "bar-number", limits::BAR_NUMBER)
    }

    /// The request lists more than 10,000 entries in `times` (`locate`) or
    /// `items` (`offset`), counted as supplied (0.3); `field` is `times` or
    /// `items`. It is the `points-per-request` limit, as for `points`.
    #[must_use]
    pub fn entries_per_request(field: &str) -> Self {
        Self::limit_exceeded(
            Some(field),
            "points-per-request",
            &limits::POINTS_PER_REQUEST.to_string(),
            &format!(
                "The request lists more than {} entries.",
                limits::POINTS_PER_REQUEST
            ),
        )
    }

    /// A located time (`times[0]`) is in a bar above 1,010,000 (0.3).
    #[must_use]
    pub fn located_bar_limit(path: &str) -> Self {
        Self::limit_exceeded(
            Some(path),
            "bar-number",
            &limits::BAR_NUMBER.to_string(),
            &format!(
                "{} is in a bar above {}.",
                display_name(path),
                limits::BAR_NUMBER
            ),
        )
    }

    /// The nearest tick of a quantized time (`times[0]`) is in a bar above
    /// 1,010,000 (0.3): the tick chosen is always the true nearest.
    #[must_use]
    pub fn tick_bar_limit(path: &str) -> Self {
        Self::limit_exceeded(
            Some(path),
            "bar-number",
            &limits::BAR_NUMBER.to_string(),
            &format!(
                "The nearest tick of {path} is in a bar above {}.",
                limits::BAR_NUMBER
            ),
        )
    }

    /// The target of an `offset` item lands in a bar above 1,010,000 (0.3);
    /// `path` is `items[0].by`, the amount that moved it.
    #[must_use]
    pub fn offset_bar_limit(path: &str) -> Self {
        Self::limit_exceeded(
            Some(path),
            "bar-number",
            &limits::BAR_NUMBER.to_string(),
            &format!(
                "{} offset lands in a bar above {}.",
                entry_label(path),
                limits::BAR_NUMBER
            ),
        )
    }

    /// The target of an `offset` item lies before the start of bar 1, beat 1
    /// (0.3): never clamped. `path` is `items[0].by`.
    #[must_use]
    pub fn before_origin(path: &str) -> Self {
        Self::field_rule(
            path,
            "before-origin",
            format!(
                "{} offset lands before the start of bar 1.",
                entry_label(path)
            ),
        )
    }

    /// The target sample rate at `path` (`sampleRates[0]` and so on) is above
    /// 1,000,000 Hz (0.2); the limit is `sample-rate`, as for the request's own
    /// rate.
    #[must_use]
    pub fn sample_rate_limit_at(path: &str) -> Self {
        Self::above_limit(path, "sample-rate", limits::SAMPLE_RATE)
    }

    /// `sampleRates` is empty (0.2): re-expressing at no rate is refused.
    #[must_use]
    pub fn empty_sample_rates() -> Self {
        Self::field_rule(
            "sampleRates",
            "allowed-range",
            "Sample rates must list at least one rate.",
        )
    }

    /// The span at `path` (`points[0].span` and so on) is above the number of
    /// beat spans in a bar, `number_of_spans` (0.2).
    #[must_use]
    pub fn span_range(path: &str, number_of_spans: usize) -> Self {
        Self::field_rule(
            path,
            "allowed-range",
            format!(
                "{} must be from 1 to {number_of_spans}.",
                display_name(path)
            ),
        )
    }

    /// The fraction (or remainder) at `path` is not at least 0 and below 1
    /// (0.2). The remainder of a `locate` time (`times[0].remainder`, 0.3) has
    /// its own wording ("below 1").
    #[must_use]
    pub fn fraction_range(path: &str) -> Self {
        let upper = if path.starts_with("times[") {
            "below 1"
        } else {
            "less than 1"
        };
        Self::field_rule(
            path,
            "allowed-range",
            format!("{} must be at least 0 and {upper}.", display_name(path)),
        )
    }

    /// The denominator at `path` (`points[0].fraction.denominator` and so on) is
    /// 0 (0.2): `positive-whole-number`, as for any whole number below 1.
    #[must_use]
    pub fn denominator_positive(path: &str) -> Self {
        Self::positive_whole_number(path)
    }

    /// The request would produce more than 200,000 distinct positions (BR4.9),
    /// with a suggestion for what to try instead.
    #[must_use]
    pub fn positions_limit() -> Self {
        ErrorBody {
            suggestion: Some(
                "Use a narrower range, fewer subdivision rows or a coarser division.".to_owned(),
            ),
            ..Self::limit_exceeded_body(
                None,
                "positions",
                &limits::POSITIONS.to_string(),
                &format!(
                    "This request would produce more than {} positions.",
                    limits::POSITIONS
                ),
            )
        }
        .into()
    }

    /// The engine failed (BR5.2).
    #[must_use]
    pub fn engine_failure() -> Self {
        Self::with_rule(
            ErrorCode::InternalFailure,
            "engine-failure",
            "The engine failed. Try again.",
        )
    }

    /// The WebAssembly module could not load or start (BR5.3). Only a browser
    /// can see this error (the module that would have to report it never
    /// loaded), and a page that failed to start is cleared only by reloading
    /// it, so the message says to reload.
    #[must_use]
    pub fn wasm_start_failure() -> Self {
        Self::with_rule(
            ErrorCode::InternalFailure,
            "wasm-start-failure",
            "The engine could not start in the browser. Reload the page to try again.",
        )
    }

    /// A required exact value is beyond `2^127 - 1` (BR2.3).
    #[must_use]
    pub fn unrepresentable_value() -> Self {
        ErrorBody {
            limit: Some(Limit {
                name: "exact-integer-magnitude".to_owned(),
                value: limits::EXACT_INTEGER_MAGNITUDE.to_owned(),
            }),
            ..Self::rule_body(
                ErrorCode::UnrepresentableValue,
                "exact-value-bound",
                "A required exact value is too large to represent.",
            )
        }
        .into()
    }

    /// A required exact value is beyond `2^127 - 1`, and `path` names where
    /// (0.2): a request component (`points[0].fraction.denominator`) or the
    /// point whose reduced output needs the value (`points[1]`).
    #[must_use]
    pub fn unrepresentable_at(path: &str) -> Self {
        Self::unrepresentable_value().at_field(path)
    }
}
