//! The typed error: the contract's `ContractError` (C1).
//!
//! Exactly one error is returned for an unanswered request, the first problem
//! found (BR1.7). The constructors for each case, with the fixed wording of
//! BR6.1, are in `messages`.

use serde::{Deserialize, Serialize};
use std::ops::Deref;

/// The stable error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorCode {
    /// The request is not one readable JSON document.
    MalformedRequest,
    /// A field is missing, of the wrong type, or not allowed.
    InvalidField,
    /// The version is well formed but not supported.
    UnsupportedVersion,
    /// A value is above a documented input limit.
    LimitExceeded,
    /// A required exact result is beyond `2^127 - 1`.
    UnrepresentableValue,
    /// The request passed the decoder but is outside the first slice.
    NotYetSupported,
    /// The engine or its host failed.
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
    /// The requested version when it is supported, otherwise the highest
    /// supported version.
    pub version: String,
    /// What the request asked for, when it can be read as a string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_version: Option<String>,
    /// The stable code.
    pub code: ErrorCode,
    /// The request path at fault.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// The public rule name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    /// The limit that was exceeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
    /// Plain language, shown first.
    pub message: String,
    /// What to try instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
    /// The supported versions, for `unsupported-version`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supported_versions: Option<Vec<String>>,
}

/// The one error returned for a request that is not answered. Its fields are
/// those of [`ErrorBody`], reached directly (`error.code`, `error.message`).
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
