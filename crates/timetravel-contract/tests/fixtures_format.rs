//! Tests for the fixture formats of contract section C4 (`RecordedExample` and
//! `RawInputCase`). Written before the behaviour.

use timetravel_contract::fixtures::{RawInput, parse_grid_fixture, parse_raw_input_case};
use timetravel_contract::{ErrorCode, Outcome, decode_request, encode_error};

const INVALID_UTF_8: &str = r#"{ "name": "invalid-utf-8", "description": "A request whose bytes are not valid UTF-8, run through the command line tool and the shared byte decoder.",
  "input": { "bytesHex": "7b2276657273696f6e223a22302e31222c2278223a22ff227d" },
  "expected": { "kind": "error", "version": "0.1", "code": "malformed-request", "rule": "not-utf-8",
                "message": "The request is not valid UTF-8 text." } }"#;

const WRONG_TYPE: &str = r#"{ "name": "wrong-type-sample-rate", "description": "Sample rate written as text.",
  "input": { "text": "{\"version\":\"0.1\",\"tempo\":{\"value\":\"120\",\"note\":\"quarter\"},\"meter\":{\"numerator\":4,\"denominator\":4},\"beatGrouping\":[1,1,1,1],\"sampleRate\":\"48000\",\"startBar\":1,\"barCount\":1,\"divisions\":[5,6]}" },
  "expected": { "kind": "error", "version": "0.1", "code": "invalid-field", "field": "sampleRate", "rule": "wrong-type",
                "message": "Sample rate must be a whole number, not text." } }"#;

#[test]
fn fixtures_parse_the_contracts_own_raw_input_examples() {
    let case = parse_raw_input_case(INVALID_UTF_8).unwrap();
    assert_eq!(case.name, "invalid-utf-8");
    let RawInput::Bytes(bytes) = &case.input else {
        panic!("a bytesHex input must be bytes");
    };
    assert_eq!(bytes.len(), 25);
    assert_eq!(case.input.to_bytes(), *bytes);
    assert_eq!(case.expected.code, ErrorCode::MalformedRequest);
    // The shared decoder produces exactly the recorded error.
    assert_eq!(decode_request(&case.input.to_bytes()), Err(case.expected));

    let case = parse_raw_input_case(WRONG_TYPE).unwrap();
    assert_eq!(case.name, "wrong-type-sample-rate");
    assert!(matches!(&case.input, RawInput::Text(text) if text.starts_with("{\"version\"")));
    let error = decode_request(&case.input.to_bytes()).unwrap_err();
    assert_eq!(error, case.expected);
    assert_eq!(
        encode_error(&error),
        encode_error(&case.expected),
        "the recorded error is the very error the decoder returns"
    );
}

#[test]
fn fixtures_a_grid_fixture_keeps_the_request_text_as_written() {
    let text = r#"{
  "name": "one-bar",
  "description": "A request and its outcome.",
  "request": {  "version": "0.1",
    "tempo": {"value":"120","note":"quarter"}  },
  "expected": { "kind": "error", "version": "0.1", "code": "not-yet-supported", "rule": "first-slice-subset", "message": "m" }
}"#;
    let fixture = parse_grid_fixture(text).unwrap();
    assert_eq!(fixture.name, "one-bar");
    assert_eq!(fixture.description, "A request and its outcome.");
    // The request is the document exactly as it would be sent.
    assert_eq!(
        fixture.request,
        "{  \"version\": \"0.1\",\n    \"tempo\": {\"value\":\"120\",\"note\":\"quarter\"}  }"
    );
    assert!(
        matches!(fixture.expected, Outcome::Error(ref error) if error.code == ErrorCode::NotYetSupported)
    );
}

#[test]
fn fixtures_are_strict_about_their_own_shape() {
    let valid = |extra: &str| {
        format!(
            r#"{{"name":"n","description":"d","input":{{"text":"{{}}"}},"expected":{{"kind":"error","version":"0.1","code":"not-json","message":"m"}}{extra}}}"#
        )
    };
    // The code must be one of the contract's codes.
    assert!(parse_raw_input_case(&valid("")).is_err());

    let good = |input: &str, extra: &str| {
        format!(
            r#"{{"name":"n","description":"d","input":{input},"expected":{{"kind":"error","version":"0.1","code":"malformed-request","message":"m"}}{extra}}}"#
        )
    };
    assert!(parse_raw_input_case(&good(r#"{"text":"{}"}"#, "")).is_ok());
    // An unknown property (additionalProperties: false) is refused.
    assert!(parse_raw_input_case(&good(r#"{"text":"{}"}"#, r#","extra":1"#)).is_err());
    assert!(parse_raw_input_case(&good(r#"{"text":"{}","extra":1}"#, "")).is_err());
    // Exactly one of text and bytesHex.
    assert!(parse_raw_input_case(&good(r#"{"text":"{}","bytesHex":"7b7d"}"#, "")).is_err());
    assert!(parse_raw_input_case(&good("{}", "")).is_err());
    // Hex is lowercase and even in length.
    assert!(parse_raw_input_case(&good(r#"{"bytesHex":"7b7d"}"#, "")).is_ok());
    assert!(parse_raw_input_case(&good(r#"{"bytesHex":"7B7D"}"#, "")).is_err());
    assert!(parse_raw_input_case(&good(r#"{"bytesHex":"7b7"}"#, "")).is_err());
    assert!(parse_raw_input_case(&good(r#"{"bytesHex":"zz"}"#, "")).is_err());
    assert!(parse_raw_input_case(&good(r#"{"bytesHex":""}"#, "")).is_ok());
    // Missing required properties and malformed documents are errors, not panics.
    assert!(parse_raw_input_case(r#"{"name":"n"}"#).is_err());
    assert!(parse_raw_input_case("not json").is_err());
    assert!(parse_grid_fixture(r#"{"name":"n","description":"d","expected":{}}"#).is_err());
    assert!(parse_grid_fixture("[]").is_err());
}
