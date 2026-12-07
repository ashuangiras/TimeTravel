//! Writing and reading the contract's messages as text (C1).
//!
//! The same typed value always gives the same text, byte for byte, so the
//! library, the command line tool and the bridge agree (BR4.6, NFR10.1). Field
//! order is the contract's; documents are compact, with no extra whitespace.

use serde::Serialize;

use crate::error::ContractError;
use crate::request::GridRequest;
use crate::result::{Answer, AnswerOutcome, GridResult, Outcome};

/// Why a text could not be read as an outcome.
///
/// The text inside is the JSON reader's description, for people; it is not
/// stable and not meant to be matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutcomeError(pub String);

/// The text written if serialization itself ever failed. It cannot for these
/// plain types, but the encoder never panics and never writes nothing.
const FALLBACK: &str = r#"{"kind":"error","version":"0.1","code":"internal-failure","rule":"engine-failure","message":"The engine failed. Try again."}"#;

#[derive(Serialize)]
#[serde(tag = "kind")]
enum OutcomeRef<'a> {
    #[serde(rename = "grid-result")]
    GridResult(&'a GridResult),
    #[serde(rename = "error")]
    Error(&'a ContractError),
}

fn to_text(outcome: &OutcomeRef<'_>) -> String {
    serde_json::to_string(outcome).unwrap_or_else(|_| FALLBACK.to_owned())
}

/// A JSON string literal for `text`, escaped.
pub(crate) fn string_literal(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_owned())
}

fn list(items: impl Iterator<Item = String>) -> String {
    format!("[{}]", items.collect::<Vec<_>>().join(","))
}

/// Writes a request as one compact JSON document, in the contract's field
/// order. Integers are written exactly as the typed request holds them, at any
/// size, and `dotted` only when it is `true`.
#[must_use]
pub fn encode_request(request: &GridRequest) -> String {
    let dotted = if request.tempo.dotted {
        r#","dotted":true"#
    } else {
        ""
    };
    let rounding = request
        .frame_rounding
        .as_deref()
        .map(|value| format!(r#","frameRounding":{}"#, string_literal(value)))
        .unwrap_or_default();
    format!(
        concat!(
            r#"{{"version":{version},"tempo":{{"value":{value},"note":{note}{dotted}}},"#,
            r#""meter":{{"numerator":{numerator},"denominator":{denominator}}},"#,
            r#""beatGrouping":{grouping},"sampleRate":{rate},"startBar":{start},"#,
            r#""barCount":{count},"divisions":{divisions}{rounding}}}"#
        ),
        version = string_literal(request.version.as_str()),
        value = string_literal(&request.tempo.value),
        note = string_literal(&request.tempo.note),
        dotted = dotted,
        numerator = request.meter.numerator,
        denominator = request.meter.denominator,
        grouping = list(request.beat_grouping.iter().map(ToString::to_string)),
        rate = request.sample_rate,
        start = request.start_bar,
        count = request.bar_count,
        divisions = list(request.divisions.iter().map(ToString::to_string)),
        rounding = rounding,
    )
}

/// Writes a result as one compact JSON document with `kind: "grid-result"`.
///
/// It is the line the command line tool writes on standard output (which adds
/// a newline) and the text the bridge returns, byte for byte.
#[must_use]
pub fn encode_result(result: &GridResult) -> String {
    to_text(&OutcomeRef::GridResult(result))
}

/// Writes an error as one compact JSON document with `kind: "error"`.
///
/// It is the line the command line tool writes on standard error (which adds a
/// newline) and the text the bridge returns, byte for byte.
#[must_use]
pub fn encode_error(error: &ContractError) -> String {
    to_text(&OutcomeRef::Error(error))
}

/// Writes an outcome: the result when there is one, otherwise the error.
#[must_use]
pub fn encode_outcome(outcome: &Result<GridResult, ContractError>) -> String {
    match outcome {
        Ok(result) => encode_result(result),
        Err(error) => encode_error(error),
    }
}

/// Writes an answer of any operation as one compact JSON document, with `kind`
/// `grid-result`, `resolve-result`, `reexpress-result`, `locate-result` or
/// `offset-result`. For [`Answer::Grid`] it is the text [`encode_result`] writes,
/// byte for byte.
///
/// # Examples
///
/// ```
/// use timetravel_contract::{Answer, LocateResult, encode_answer};
///
/// let answer = Answer::Locate(LocateResult {
///     version: "0.3".to_owned(),
///     located: Vec::new(),
///     unavailable_spans: Vec::new(),
/// });
/// assert_eq!(
///     encode_answer(&answer),
///     r#"{"kind":"locate-result","version":"0.3","located":[],"unavailableSpans":[]}"#
/// );
/// ```
#[must_use]
pub fn encode_answer(answer: &Answer) -> String {
    serde_json::to_string(answer).unwrap_or_else(|_| FALLBACK.to_owned())
}

/// Writes the outcome of a request of any operation: the answer when there is
/// one, otherwise the error ([`encode_error`]). It is the line the command line
/// tool writes and the text the bridge returns.
#[must_use]
pub fn encode_answer_outcome(outcome: &Result<Answer, ContractError>) -> String {
    match outcome {
        Ok(answer) => encode_answer(answer),
        Err(error) => encode_error(error),
    }
}

/// Reads an outcome document of any operation, telling a result from an error
/// by `kind`. Fields this version does not know are ignored, as a caller must.
/// It reads the shape of the document only, as [`decode_outcome`] does.
///
/// # Errors
/// An [`OutcomeError`] describing why the text is not an outcome.
///
/// # Examples
///
/// ```
/// use timetravel_contract::{Answer, AnswerOutcome, decode_answer};
///
/// let text = r#"{"kind":"resolve-result","version":"0.2","points":[],"unavailableSpans":[]}"#;
/// let Ok(AnswerOutcome::Answer(Answer::Resolve(result))) = decode_answer(text) else {
///     panic!("a resolve result");
/// };
/// assert!(result.points.is_empty());
/// ```
pub fn decode_answer(text: &str) -> Result<AnswerOutcome, OutcomeError> {
    serde_json::from_str(text).map_err(|error| OutcomeError(error.to_string()))
}

/// Reads an outcome document, telling a result from an error by `kind`. Fields
/// this version does not know are ignored, as a caller must (BR1.4).
///
/// It reads the shape of the document only; it does not check the contract's
/// invariants (lowest terms, ascending order) of what it reads.
///
/// # Errors
/// An [`OutcomeError`] describing why the text is not an outcome.
///
/// # Examples
///
/// ```
/// use timetravel_contract::{ErrorCode, Outcome, decode_outcome};
///
/// // The empty-input error (`fixtures/raw/empty-input.json`) with a field that
/// // contract version 0.1 does not define: the field is ignored.
/// let text = r#"{"kind":"error","version":"0.1","code":"malformed-request","rule":"empty-input","message":"The request is empty. Send one JSON request.","addedLater":true}"#;
/// let Ok(Outcome::Error(error)) = decode_outcome(text) else {
///     panic!("an error document");
/// };
/// assert_eq!(error.code, ErrorCode::MalformedRequest);
/// assert_eq!(error.rule.as_deref(), Some("empty-input"));
///
/// // Text that is not an outcome document is an `OutcomeError`, not a panic.
/// assert!(decode_outcome(r#"{"kind":"something-else"}"#).is_err());
/// assert!(decode_outcome("not JSON").is_err());
/// ```
pub fn decode_outcome(text: &str) -> Result<Outcome, OutcomeError> {
    serde_json::from_str(text).map_err(|error| OutcomeError(error.to_string()))
}
