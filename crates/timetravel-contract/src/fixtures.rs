//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The fixture formats of contract section C4: grid fixtures (`RecordedExample`)
//! and raw-input cases (`RawInputCase`).
//!
//! U1 records its own fixtures in these formats and U2 reuses them. The shapes
//! are strict, as the schema says (`additionalProperties: false`). A grid
//! fixture keeps its request exactly as written, so a check can send it
//! unchanged; its expected outcome is typed.

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::error::ContractError;
use crate::result::Outcome;

/// Why a fixture file could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureError(pub String);

/// A grid fixture: one request and its expected outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridFixture {
    /// The stable, unique example name.
    pub name: String,
    /// What the example shows.
    pub description: String,
    /// The request document exactly as it would be sent.
    pub request: String,
    /// The expected result or error.
    pub expected: Outcome,
}

/// Raw input exactly as it arrives at the command line or the bridge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawInput {
    /// Raw JSON text.
    Text(String),
    /// Raw bytes, for input that is not valid UTF-8.
    Bytes(Vec<u8>),
}

impl RawInput {
    /// The input as the bytes a surface receives.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Text(text) => text.as_bytes().to_vec(),
            Self::Bytes(bytes) => bytes.clone(),
        }
    }
}

/// A raw-input case: a boundary test and its expected error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawInputCase {
    /// The stable, unique case name.
    pub name: String,
    /// What the case shows.
    pub description: String,
    /// The input.
    pub input: RawInput,
    /// The expected error.
    pub expected: ContractError,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GridFixtureWire {
    name: String,
    description: String,
    request: Box<RawValue>,
    expected: Outcome,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InputWire {
    text: Option<String>,
    #[serde(rename = "bytesHex")]
    bytes_hex: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawInputCaseWire {
    name: String,
    description: String,
    input: InputWire,
    expected: Outcome,
}

fn fail(message: impl Into<String>) -> FixtureError {
    FixtureError(message.into())
}

/// Reads a grid fixture file.
///
/// # Errors
/// A [`FixtureError`] when the text is not a fixture of the C4 shape.
pub fn parse_grid_fixture(text: &str) -> Result<GridFixture, FixtureError> {
    let wire: GridFixtureWire =
        serde_json::from_str(text).map_err(|error| fail(error.to_string()))?;
    let request = wire.request.get();
    if !request.starts_with('{') {
        return Err(fail("a grid fixture's request must be a JSON object"));
    }
    Ok(GridFixture {
        name: wire.name,
        description: wire.description,
        request: request.to_owned(),
        expected: wire.expected,
    })
}

/// Reads lowercase hexadecimal, two digits to a byte.
fn bytes_from_hex(hex: &str) -> Result<Vec<u8>, FixtureError> {
    let digits = hex
        .bytes()
        .map(|byte| match byte {
            b'0'..=b'9' => Ok(byte - b'0'),
            b'a'..=b'f' => Ok(byte - b'a' + 10),
            _ => Err(fail("bytesHex must be lowercase hexadecimal")),
        })
        .collect::<Result<Vec<u8>, FixtureError>>()?;
    if digits.len() % 2 != 0 {
        return Err(fail("bytesHex must have an even number of digits"));
    }
    Ok(digits
        .chunks_exact(2)
        .map(|pair| pair.iter().fold(0_u8, |acc, digit| (acc << 4) | digit))
        .collect())
}

/// Reads a raw-input case file.
///
/// # Errors
/// A [`FixtureError`] when the text is not a raw-input case of the C4 shape.
pub fn parse_raw_input_case(text: &str) -> Result<RawInputCase, FixtureError> {
    let wire: RawInputCaseWire =
        serde_json::from_str(text).map_err(|error| fail(error.to_string()))?;
    let input = match (wire.input.text, wire.input.bytes_hex) {
        (Some(text), None) => RawInput::Text(text),
        (None, Some(hex)) => RawInput::Bytes(bytes_from_hex(&hex)?),
        _ => return Err(fail("input must hold exactly one of text and bytesHex")),
    };
    let Outcome::Error(expected) = wire.expected else {
        return Err(fail("a raw-input case expects an error"));
    };
    Ok(RawInputCase {
        name: wire.name,
        description: wire.description,
        input,
        expected,
    })
}
