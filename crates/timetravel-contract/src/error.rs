//! The typed error: the contract's `ContractError` (C1).
//!
//! Exactly one error is returned for an unanswered request, the first problem
//! found (BR1.7). The constructors for each case, with the fixed wording of
//! BR6.1, are in `messages`.

use serde::{Deserialize, Serialize};
use std::ops::Deref;

use crate::version::ContractVersion;

/// The stable error codes.
///
/// Match on the variant; [`ErrorCode::as_str`] gives the code as written on the
/// wire. Each code has its own `rule` names; a caller that meets a rule name
/// it does not know under a code it knows treats it as that code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorCode {
    /// The request is not one readable JSON document.
    ///
    /// Rules: `empty-input`, `not-utf-8`, `not-json`, `duplicate-key`,
    /// `not-an-object`, and `unexpected-argument`, which only the command line
    /// tool returns, when it is started with an argument.
    MalformedRequest,
    /// A field is missing, of the wrong type, or not allowed.
    ///
    /// It names the `field` and the `rule`: `required`, `wrong-type`,
    /// `unknown-field`, `whole-number`, `version-format`,
    /// `positive-whole-number`, `tempo-text`, `greater-than-zero`,
    /// `allowed-value`, `allowed-range` or `grouping-sum`, from contract
    /// 0.2 also `decimal-text` and `item-form`, and from 0.3 also
    /// `before-origin` (an `offset` target before the start of bar 1), and
    /// from 0.4 also `unit-mix` (a `coincidence` request that mixes `spans`
    /// with another unit in an unequal grouping; the engine raises it), and
    /// from 0.5 also `tempo-ratio-text` and `tempo-ratio-denominator` (a ratio
    /// tempo such as `400/3` that is badly written, or whose denominator is
    /// zero), and from 0.7 also `change-order` (the bar of a `changes` entry is
    /// not greater than the bar of the entry before it).
    InvalidField,
    /// The version is well formed but not supported.
    ///
    /// It carries `requested_version` and `supported_versions`.
    UnsupportedVersion,
    /// A value is above a documented input limit.
    ///
    /// It carries the [`Limit`], the `field` for a field limit, and a
    /// `suggestion` for the `positions` limit.
    LimitExceeded,
    /// A required exact result is beyond `2^127 - 1`.
    ///
    /// Rule `exact-value-bound`, limit `exact-integer-magnitude`. No grid
    /// request within the documented limits reaches it. From contract 0.2 a
    /// `resolve` or `reexpress` request can, and then `field` names the request
    /// component (`points[0].fraction.denominator`) or the point whose output
    /// needs the value (`points[1]`). From 0.3 a `locate` or `offset` request
    /// can as well: `field` names the item whose required reduced output needs
    /// it (`times[0]`, `items[0]`), never a wide intermediate or an offset's
    /// source coordinate.
    UnrepresentableValue,
    /// The request passed the decoder but is outside the first slice.
    ///
    /// **Reserved**: the first slice (U1) returned it for every request outside
    /// its two cases (rule `first-slice-subset`). This build never returns it;
    /// it stays in the vocabulary so that a recorded U1 answer can still be
    /// read. It never meant that a request was valid.
    NotYetSupported,
    /// The engine or its host failed.
    ///
    /// Rules: `engine-failure`, and `wasm-start-failure`, which the bridge
    /// itself never returns: a host that could not start the WebAssembly
    /// module builds it (`timetravel_bridge::start_failure_document` is its
    /// text).
    InternalFailure,
}

impl ErrorCode {
    /// The code as written on the wire.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MalformedRequest => "malformed-request",
            Self::InvalidField => "invalid-field",
            Self::UnsupportedVersion => "unsupported-version",
            Self::LimitExceeded => "limit-exceeded",
            Self::UnrepresentableValue => "unrepresentable-value",
            Self::NotYetSupported => "not-yet-supported",
            Self::InternalFailure => "internal-failure",
        }
    }
}

/// A named limit and its value, as decimal text.
///
/// The names are those of [`crate::limits`]: `request-bytes`,
/// `json-nesting-depth`, `tempo-whole-digits`, `tempo-decimal-digits`,
/// (from 0.5 also `tempo-numerator-digits` and `tempo-denominator-digits`),
/// `sample-rate`, `start-bar`, `bar-count`, `division`,
/// `divisions-per-request` and `positions` (all `limit-exceeded`), from
/// contract 0.2 also `points-per-request`, `bar-number` and
/// `sample-rates-per-request`, and `exact-integer-magnitude`
/// (`unrepresentable-value`). Contract 0.3 adds no limit name:
/// `points-per-request` counts `times` and `items` too, and `bar-number` bounds
/// a located bar, a quantized tick's bar and an offset target's bar. Contract
/// 0.7 adds `changes-per-request` (at `changes`; `bar-number` also bounds the
/// bar of a change) and `unavailable-entries` (no `field`: a computed bound).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limit {
    /// The public limit name, for example `tempo-whole-digits`.
    pub name: String,
    /// The limit's value, a canonical decimal string.
    pub value: String,
}

/// The fields of one error. [`ContractError`] boxes it so that a `Result` that
/// carries an error stays small.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorBody {
    /// The contract version of the error document. A request's own version
    /// once the decoder has identified it as a supported one (an error found
    /// after that point, from contract 0.2, D2). Before that, and for every
    /// error built outside a decoded request, `"0.1"`
    /// ([`CURRENT_VERSION`](crate::CURRENT_VERSION)). The version the request
    /// named is in `requested_version`, which appears only on the
    /// `version-format` and `unsupported-version` errors.
    pub version: String,
    /// The version the request named. It appears only on the `version-format`
    /// (`invalid-field`) and `unsupported-version` errors; every other error
    /// leaves it out, even when the request's version is a string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_version: Option<String>,
    /// The stable code.
    pub code: ErrorCode,
    /// The request path at fault, such as `tempo.value`, `beatGrouping[0]` or
    /// `divisions[2]` (entries count from 0), or an unknown field's own path
    /// (`tempo.bogus`). Absent when no single field is at fault, as for
    /// `malformed-request`, `unsupported-version` and the `positions` limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// The public rule name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    /// The limit that was exceeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
    /// Plain language, shown first. Match on `code` and `rule`, not on this
    /// text.
    pub message: String,
    /// What to try instead: present on the `positions` limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
    /// The supported versions, for `unsupported-version`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supported_versions: Option<Vec<String>>,
}

/// The one error returned for a request that is not answered. Its fields are
/// those of [`ErrorBody`], reached directly (`error.code`, `error.message`).
///
/// It implements neither `std::fmt::Display` nor `std::error::Error`: it is a
/// value to match on, by [`ErrorCode`] (and by `rule` where a code has
/// several), with `message` to show to a person. [`crate::encode_error`]
/// writes it as the error document the command line tool and the bridge
/// produce.
///
/// The constructor functions listed on this page are internal: TimeTravel
/// builds its own errors with them, and they may change without notice.
///
/// # Examples
///
/// ```
/// use timetravel_contract::{ErrorCode, decode_request, encode_error};
///
/// // An empty request (`fixtures/raw/empty-input.json`).
/// let Err(error) = decode_request(b"") else {
///     panic!("an empty request is refused");
/// };
/// assert_eq!(error.code, ErrorCode::MalformedRequest);
/// assert_eq!(error.code.as_str(), "malformed-request");
/// assert_eq!(error.rule.as_deref(), Some("empty-input"));
/// assert_eq!(error.field, None);
/// assert_eq!(error.message, "The request is empty. Send one JSON request.");
///
/// // The error document, as the command line tool and the bridge write it.
/// assert_eq!(
///     encode_error(&error),
///     r#"{"kind":"error","version":"0.1","code":"malformed-request","rule":"empty-input","message":"The request is empty. Send one JSON request."}"#
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ContractError(Box<ErrorBody>);

impl Deref for ContractError {
    type Target = ErrorBody;

    fn deref(&self) -> &ErrorBody {
        &self.0
    }
}

impl From<ErrorBody> for ContractError {
    fn from(body: ErrorBody) -> Self {
        Self(Box::new(body))
    }
}

impl ContractError {
    /// The same error with the envelope `version` set to the request's version,
    /// which is how an error found after the decoder identified a supported
    /// version carries it (contract 0.2, D2). Nothing else changes. An error
    /// found before that, and every error built outside a decoded request,
    /// keeps [`CURRENT_VERSION`](crate::CURRENT_VERSION) (`0.1`).
    #[must_use]
    pub fn at_version(mut self, version: &ContractVersion) -> Self {
        self.0.version = version.as_str().to_owned();
        self
    }

    /// The same error with `field` set to `path`.
    pub(crate) fn at_field(mut self, path: &str) -> Self {
        self.0.field = Some(path.to_owned());
        self
    }
}
