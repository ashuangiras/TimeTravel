//! Tests for the fixture formats of contract section C4 (`RecordedExample` and
//! `RawInputCase`). Written before the behaviour.

use std::fs;

use timetravel_contract::fixtures::{
    InverseCase, RawInput, parse_grid_fixture, parse_inverse_case, parse_operation_example,
    parse_raw_input_case,
};
use timetravel_contract::{
    Answer, AnswerOutcome, AnyRequest, ErrorCode, Outcome, decode_any_request, decode_request,
    encode_error,
};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures");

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

// ---------------------------------------------------------------------------
// The 0.2 shapes: operation examples and inverse cases
// ---------------------------------------------------------------------------

fn files_in(folder: &str) -> Vec<(String, String)> {
    let mut files: Vec<_> = fs::read_dir(format!("{FIXTURES}/{folder}"))
        .unwrap_or_else(|error| panic!("{folder}: {error}"))
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable fixture");
            (path.display().to_string(), text)
        })
        .collect()
}

#[test]
fn fixtures_every_operation_example_parses_and_its_request_decodes_to_its_operation() {
    let mut count = 0;
    for (folder, expected_operation) in [
        ("envelope", "grid"),
        ("resolve", "resolve"),
        ("reexpress", "reexpress"),
    ] {
        for (path, text) in files_in(folder) {
            let example =
                parse_operation_example(&text).unwrap_or_else(|error| panic!("{path}: {error:?}"));
            assert!(example.request.starts_with('{'), "{path}");
            assert!(
                !example.name.is_empty() && !example.description.is_empty(),
                "{path}"
            );
            assert!(path.ends_with(&format!("{}.json", example.name)), "{path}");
            let request = decode_any_request(example.request.as_bytes())
                .unwrap_or_else(|error| panic!("{path}: {error:?}"));
            let operation = match (&request, &example.expected) {
                (AnyRequest::Grid(_), AnswerOutcome::Answer(Answer::Grid(_))) => "grid",
                (AnyRequest::Resolve(_), AnswerOutcome::Answer(Answer::Resolve(_))) => "resolve",
                (AnyRequest::Reexpress(_), AnswerOutcome::Answer(Answer::Reexpress(_))) => {
                    "reexpress"
                }
                other => panic!("{path}: request and result differ: {other:?}"),
            };
            assert_eq!(operation, expected_operation, "{path}");
            count += 1;
        }
    }
    assert_eq!(count, 14);
}

#[test]
fn fixtures_an_operation_example_keeps_its_request_as_written_and_is_strict() {
    let text = r#"{
  "name": "x",
  "description": "d",
  "request": {  "version": "0.2",  "operation": "resolve" },
  "expected": { "kind": "resolve-result", "version": "0.2", "points": [], "unavailableSpans": [] }
}"#;
    let example = parse_operation_example(text).expect("an example");
    assert_eq!(
        example.request,
        r#"{  "version": "0.2",  "operation": "resolve" }"#
    );
    assert!(matches!(
        example.expected,
        AnswerOutcome::Answer(Answer::Resolve(_))
    ));
    // An error is an allowed expectation too.
    let error = text.replace(
        r#"{ "kind": "resolve-result", "version": "0.2", "points": [], "unavailableSpans": [] }"#,
        r#"{ "kind": "error", "version": "0.2", "code": "invalid-field", "message": "m" }"#,
    );
    assert!(matches!(
        parse_operation_example(&error).map(|example| example.expected),
        Ok(AnswerOutcome::Error(_))
    ));
    // Strict: an unknown property, a missing one, a request that is not an object, an unknown kind.
    assert!(
        parse_operation_example(&text.replace(
            r#""description": "d","#,
            r#""description": "d", "extra": 1,"#
        ))
        .is_err()
    );
    assert!(parse_operation_example(&text.replace(r#""description": "d","#, "")).is_err());
    assert!(
        parse_operation_example(
            &text.replace(r#"{  "version": "0.2",  "operation": "resolve" }"#, "[]")
        )
        .is_err()
    );
    assert!(parse_operation_example(&text.replace("resolve-result", "locate-result")).is_err());
    assert!(parse_operation_example("[]").is_err());
    assert!(parse_operation_example("not json").is_err());
}

const PAIR: &str = r#"{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"15"}},"time":{"frame":"22050","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"2"}}"#;

fn inverse_text(pairs: &str, extra: &str) -> String {
    format!(
        r#"{{"name":"inv","description":"d","timeline":{{"tempo":{{"value":"128","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":44100}},"pairs":[{pairs}]{extra}}}"#
    )
}

#[test]
fn fixtures_the_three_inverse_files_parse_with_twenty_pairs() {
    let mut sizes = Vec::new();
    for (path, text) in files_in("inverse") {
        let case = parse_inverse_case(&text).unwrap_or_else(|error| panic!("{path}: {error:?}"));
        assert!(path.ends_with(&format!("{}.json", case.name)), "{path}");
        assert!(
            case.timeline
                .sample_rate
                .to_u64()
                .is_some_and(|rate| rate > 0),
            "{path}"
        );
        sizes.push(case.pairs.len());
    }
    assert_eq!(
        sizes,
        vec![6, 8, 6],
        "bar boundary, fractional boundaries, uneven whole frames (sorted by file name)"
    );
}

#[test]
fn fixtures_an_inverse_case_writes_the_resolve_request_for_the_pairs_it_is_asked_for() {
    let case: InverseCase = parse_inverse_case(&inverse_text(PAIR, "")).expect("a case");
    assert_eq!(case.name, "inv");
    assert_eq!(case.pairs.len(), 1);
    let expected = r#"{"version":"0.2","operation":"resolve","tempo":{"value":"128","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100,"points":[{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"15"}}]}"#;
    assert_eq!(case.resolve_request_text(&[0]), expected);
    // No pairs is an empty list; an index past the end is ignored, never a panic.
    assert!(case.resolve_request_text(&[]).ends_with(r#""points":[]}"#));
    assert_eq!(case.resolve_request_text(&[0, 7]), expected);
    // Every file's requests decode as 0.2 resolve requests with the pairs' coordinates, in order.
    for (path, text) in files_in("inverse") {
        let case = parse_inverse_case(&text).expect("a case");
        let all: Vec<usize> = (0..case.pairs.len()).collect();
        let Ok(AnyRequest::Resolve(request)) =
            decode_any_request(case.resolve_request_text(&all).as_bytes())
        else {
            panic!("{path}: a resolve request");
        };
        assert_eq!(request.points.len(), case.pairs.len(), "{path}");
        assert_eq!(request.sample_rate, case.timeline.sample_rate, "{path}");
        for (point, pair) in request.points.iter().zip(&case.pairs) {
            assert_eq!(point.bar.to_u64(), Some(pair.coordinate.bar), "{path}");
            assert_eq!(point.span.to_u64(), Some(pair.coordinate.span), "{path}");
            assert_eq!(
                point.fraction.numerator.as_str(),
                pair.coordinate.fraction.numerator,
                "{path}"
            );
            assert_eq!(
                point.fraction.denominator.as_str(),
                pair.coordinate.fraction.denominator,
                "{path}"
            );
        }
    }
}

#[test]
fn fixtures_an_inverse_case_is_strict_canonical_and_reduced() {
    assert!(parse_inverse_case(&inverse_text(PAIR, "")).is_ok());
    // An unknown property at the top, in the timeline, in a pair, in a coordinate.
    assert!(parse_inverse_case(&inverse_text(PAIR, r#","extra":1"#)).is_err());
    assert!(
        parse_inverse_case(
            &inverse_text(PAIR, "").replace(r#""sampleRate":44100"#, r#""sampleRate":44100,"x":1"#)
        )
        .is_err()
    );
    assert!(
        parse_inverse_case(&inverse_text(
            &PAIR.replace(r#""time":"#, r#""x":1,"time":"#),
            ""
        ))
        .is_err()
    );
    assert!(
        parse_inverse_case(&inverse_text(
            &PAIR.replace(r#""span":2,"#, r#""span":2,"x":1,"#),
            ""
        ))
        .is_err()
    );
    // A missing part.
    assert!(
        parse_inverse_case(&inverse_text(
            &PAIR.replace(
                r#","elapsedSeconds":{"numerator":"1","denominator":"2"}"#,
                ""
            ),
            ""
        ))
        .is_err()
    );
    assert!(parse_inverse_case(r#"{"name":"n"}"#).is_err());
    assert!(parse_inverse_case("[]").is_err());
    // Not canonical: leading zero, a sign, a number instead of text.
    for bad in [
        PAIR.replace(r#""frame":"22050""#, r#""frame":"022050""#),
        PAIR.replace(
            r#""numerator":"1","denominator":"15""#,
            r#""numerator":"01","denominator":"15""#,
        ),
        PAIR.replace(r#""frame":"22050""#, r#""frame":22050"#),
        PAIR.replace(r#""frame":"22050""#, r#""frame":"-1""#),
    ] {
        assert!(
            parse_inverse_case(&inverse_text(&bad, "")).is_err(),
            "{bad}"
        );
    }
    // Not reduced: 2/30, 0/5 for zero, a time of 2/4.
    for bad in [
        PAIR.replace(
            r#""numerator":"1","denominator":"15""#,
            r#""numerator":"2","denominator":"30""#,
        ),
        PAIR.replace(
            r#""remainder":{"numerator":"0","denominator":"1"}"#,
            r#""remainder":{"numerator":"0","denominator":"5"}"#,
        ),
        PAIR.replace(
            r#""remainder":{"numerator":"0","denominator":"1"}"#,
            r#""remainder":{"numerator":"2","denominator":"4"}"#,
        ),
        PAIR.replace(
            r#""elapsedSeconds":{"numerator":"1","denominator":"2"}"#,
            r#""elapsedSeconds":{"numerator":"2","denominator":"4"}"#,
        ),
    ] {
        assert!(
            parse_inverse_case(&inverse_text(&bad, "")).is_err(),
            "{bad}"
        );
    }
    // Out of range: a zero denominator, a remainder or fraction of 1 or more, bar or span 0.
    for bad in [
        PAIR.replace(
            r#""numerator":"1","denominator":"15""#,
            r#""numerator":"1","denominator":"0""#,
        ),
        PAIR.replace(
            r#""remainder":{"numerator":"0","denominator":"1"}"#,
            r#""remainder":{"numerator":"1","denominator":"1"}"#,
        ),
        PAIR.replace(
            r#""numerator":"1","denominator":"15""#,
            r#""numerator":"1","denominator":"1""#,
        ),
        PAIR.replace(r#""bar":1"#, r#""bar":0"#),
        PAIR.replace(r#""span":2"#, r#""span":0"#),
    ] {
        assert!(
            parse_inverse_case(&inverse_text(&bad, "")).is_err(),
            "{bad}"
        );
    }
}
