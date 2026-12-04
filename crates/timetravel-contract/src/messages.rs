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
use crate::version::{CURRENT_VERSION, SUPPORTED_VERSIONS};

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
/// (`beatGrouping[1]` is `Beat grouping[1]`).
fn display_name(path: &str) -> String {
    let (base, index) = match path.find('[') {
        Some(at) => path.split_at(at),
        None => (path, ""),
    };
    let name = match base {
        "version" => "Version",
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
        "frameRounding" => "Frame rounding",
        other => other,
    };
    format!("{name}{index}")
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

    /// A required field is missing; `path` is the field's request path.
    #[must_use]
    pub fn required(path: &str) -> Self {
        Self::field_rule(path, "required", format!("The request has no {path}."))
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

    /// The version does not define this field; `path` is its own path.
    #[must_use]
    pub fn unknown_field(path: &str) -> Self {
        Self::field_rule(
            path,
            "unknown-field",
            format!("The request has a field this version does not define: {path}."),
        )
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
    /// `tempo.note`, `meter.denominator` or `frameRounding`.
    #[must_use]
    pub fn allowed_value(path: &str) -> Self {
        let allowed = match path {
            "tempo.note" => "one of whole, half, quarter, eighth, sixteenth or thirty-second",
            "meter.denominator" => "one of 1, 2, 4, 8, 16 or 32",
            "frameRounding" => "nearest",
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
}
