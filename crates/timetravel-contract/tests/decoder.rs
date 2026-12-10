//! Tests for the shared decoder and the contract messages (BR1.1 to BR1.5, BR6.1,
//! NFR10.7, NFR10.8, NFR10.16). Written before the behaviour.
//!
//! Expected errors are written as the exact JSON text of the contract's
//! examples, so the tests also pin the field order of the encoder.

use timetravel_contract::limits;
use timetravel_contract::{
    ContractError, ContractVersion, ErrorCode, GridRequest, Outcome, WholeNumber, decode_outcome,
    decode_request, encode_error, encode_outcome, encode_request, encode_result,
};

const ONE_BAR: &str = r#"{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}"#;

fn error_text(input: &[u8]) -> String {
    match decode_request(input) {
        Ok(request) => panic!("expected an error, decoded {request:?}"),
        Err(error) => encode_error(&error),
    }
}

fn changed(from: &str, to: &str) -> String {
    assert!(ONE_BAR.contains(from), "{from} is not in the request");
    ONE_BAR.replacen(from, to, 1)
}

fn decode_ok(text: &str) -> GridRequest {
    decode_request(text.as_bytes()).expect("a request that decodes")
}

#[test]
fn decoder_accepts_the_one_bar_request_and_keeps_every_field() {
    let request = decode_ok(ONE_BAR);
    assert_eq!(request.version, ContractVersion::current());
    assert_eq!(request.tempo.value, "120");
    assert_eq!(request.tempo.note, "quarter");
    assert!(!request.tempo.dotted, "dotted defaults to false");
    assert_eq!(request.meter.numerator, WholeNumber::from(4_u64));
    assert_eq!(request.meter.denominator, WholeNumber::from(4_u64));
    assert_eq!(
        request.beat_grouping,
        vec![WholeNumber::from(1_u64); 4],
        "grouping 1+1+1+1"
    );
    assert_eq!(request.sample_rate.to_u64(), Some(48_000));
    assert_eq!(request.start_bar.to_u64(), Some(1));
    assert_eq!(request.bar_count.to_u64(), Some(1));
    assert_eq!(
        request.divisions,
        vec![WholeNumber::from(5_u64), WholeNumber::from(6_u64)]
    );
    assert_eq!(request.frame_rounding, None);
}

#[test]
fn decoder_reads_optional_fields_and_surrounding_whitespace() {
    let text = format!(
        " \n{}\t\r\n",
        changed(r#""note":"quarter""#, r#""note":"eighth","dotted":true"#).replace(
            r#""divisions":[5,6]"#,
            r#""divisions":[5,6],"frameRounding":"nearest""#
        )
    );
    let request = decode_ok(&text);
    assert_eq!(request.tempo.note, "eighth");
    assert!(request.tempo.dotted);
    assert_eq!(request.frame_rounding.as_deref(), Some("nearest"));
    // Values the decoder does not judge pass through unchanged (BR2.1).
    let other = decode_ok(&changed(
        r#""divisions":[5,6]"#,
        r#""divisions":[5,6],"frameRounding":"floor""#,
    ));
    assert_eq!(other.frame_rounding.as_deref(), Some("floor"));
}

#[test]
fn decoder_rejects_an_oversized_request_but_accepts_exactly_the_cap() {
    // Generated in the test, never stored (BR1.1).
    let mut at_cap = ONE_BAR.as_bytes().to_vec();
    at_cap.resize(limits::REQUEST_BYTES, b' ');
    assert_eq!(at_cap.len(), 1_048_576);
    assert!(
        decode_request(&at_cap).is_ok(),
        "exactly the cap is accepted"
    );

    at_cap.push(b' ');
    assert_eq!(
        error_text(&at_cap),
        r#"{"kind":"error","version":"0.1","code":"limit-exceeded","limit":{"name":"request-bytes","value":"1048576"},"message":"The request is larger than the limit of 1048576 bytes."}"#
    );
    // The size check comes first: oversized bytes are refused before they are read as UTF-8.
    let mut not_text = vec![0xff_u8; limits::REQUEST_BYTES + 1];
    not_text[0] = b'{';
    assert!(error_text(&not_text).contains(r#""name":"request-bytes""#));
}

#[test]
fn decoder_document_errors_follow_the_contract_order() {
    let malformed = |rule: &str, message: &str| {
        format!(
            r#"{{"kind":"error","version":"0.1","code":"malformed-request","rule":"{rule}","message":"{message}"}}"#
        )
    };
    assert_eq!(
        error_text(b""),
        malformed(
            "empty-input",
            "The request is empty. Send one JSON request."
        )
    );
    // The invalid-UTF-8 raw-input case from the contract (an 0xff byte inside a string).
    let invalid_utf8 = [
        0x7b, 0x22, 0x76, 0x65, 0x72, 0x73, 0x69, 0x6f, 0x6e, 0x22, 0x3a, 0x22, 0x30, 0x2e, 0x31,
        0x22, 0x2c, 0x22, 0x78, 0x22, 0x3a, 0x22, 0xff, 0x22, 0x7d,
    ];
    assert_eq!(
        error_text(&invalid_utf8),
        malformed("not-utf-8", "The request is not valid UTF-8 text.")
    );
    for not_json in [
        &br#"{"version":"#[..],
        b"{} x",
        b"   ",
        b"{'a':1}",
        b"{\"a\":01}",
        b"{\"a\":1,}",
    ] {
        assert_eq!(
            error_text(not_json),
            malformed("not-json", "The request is not valid JSON."),
            "{}",
            String::from_utf8_lossy(not_json)
        );
    }
    for not_object in ["[]", "\"x\"", "1", "null", "true", "[1,2]"] {
        assert_eq!(
            error_text(not_object.as_bytes()),
            malformed("not-an-object", "The request must be one JSON object."),
            "{not_object}"
        );
    }
}

#[test]
fn decoder_rejects_a_repeated_key_at_any_depth() {
    let duplicate = |key: &str| {
        format!(
            r#"{{"kind":"error","version":"0.1","code":"malformed-request","rule":"duplicate-key","message":"The request repeats the key {key}."}}"#
        )
    };
    assert_eq!(
        error_text(br#"{"version":"0.1","version":"0.1"}"#),
        duplicate("version")
    );
    assert_eq!(
        error_text(changed(r#""value":"120""#, r#""value":"120","value":"121""#).as_bytes()),
        duplicate("value")
    );
    // Inside an array element, and written with an escape (still the same key).
    assert_eq!(error_text(br#"{"a":[{"x":1,"x":2}]}"#), duplicate("x"));
    assert_eq!(error_text(br#"{"a":1,"\u0061":2}"#), duplicate("a"));
    // The earliest repeat in the document is the one reported.
    assert_eq!(
        error_text(br#"{"a":{"x":1,"x":2},"b":1,"b":2}"#),
        duplicate("x")
    );
    // A repeat is a document error, found before the root is judged an object.
    assert_eq!(error_text(br#"[{"x":1,"x":2}]"#), duplicate("x"));
    // Depth must not crash the decoder, and valid JSON is judged by its depth,
    // never called invalid for it (see tests/nesting.rs).
    let deep = format!("{}1{}", "[".repeat(100_000), "]".repeat(100_000));
    assert!(error_text(deep.as_bytes()).contains(r#""name":"json-nesting-depth""#));
    let deep_invalid = format!("{}1", "[".repeat(100_000));
    assert!(error_text(deep_invalid.as_bytes()).contains(r#""rule":"not-json""#));
}

#[test]
fn decoder_version_cases() {
    let version_error = |tail: &str| format!(r#"{{"kind":"error","version":"0.1",{tail}}}"#);
    // Missing, wrong type, malformed, unsupported.
    let no_version = ONE_BAR.replacen(r#""version":"0.1","#, "", 1);
    assert_eq!(
        error_text(no_version.as_bytes()),
        version_error(
            r#""code":"invalid-field","field":"version","rule":"required","message":"The request has no version.""#
        )
    );
    assert_eq!(
        error_text(changed(r#""version":"0.1""#, r#""version":0.1"#).as_bytes()),
        version_error(
            r#""code":"invalid-field","field":"version","rule":"wrong-type","message":"Version must be text, not a number.""#
        )
    );
    // "99" is not major.minor; "99.0" is well formed but not supported.
    assert_eq!(
        error_text(changed(r#""version":"0.1""#, r#""version":"99""#).as_bytes()),
        r#"{"kind":"error","version":"0.1","requestedVersion":"99","code":"invalid-field","field":"version","rule":"version-format","message":"The version must be written as major.minor, such as 0.1."}"#
    );
    assert_eq!(
        error_text(changed(r#""version":"0.1""#, r#""version":"99.0""#).as_bytes()),
        r#"{"kind":"error","version":"0.1","requestedVersion":"99.0","code":"unsupported-version","message":"Contract version 99.0 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
    );
    for bad in ["v1", "1.0.0", "", "1.", ".1", "1.x", " 0.1"] {
        let text = changed(r#""version":"0.1""#, &format!(r#""version":"{bad}""#));
        assert!(
            error_text(text.as_bytes()).contains(r#""rule":"version-format""#),
            "version {bad:?}"
        );
    }
    // A well-formed unsupported version is not the supported "0.1" even when it looks close.
    let text = changed(r#""version":"0.1""#, r#""version":"0.10""#);
    assert!(error_text(text.as_bytes()).contains(r#""code":"unsupported-version""#));
    // The version is judged before unknown fields (BR1.7).
    assert!(
        error_text(br#"{"version":"99.0","bogus":1}"#).contains(r#""code":"unsupported-version""#)
    );
}

#[test]
fn decoder_refuses_unknown_fields_at_any_depth_with_their_path() {
    let unknown = |path: &str| {
        format!(
            r#"{{"kind":"error","version":"0.1","code":"invalid-field","field":"{path}","rule":"unknown-field","message":"The request has a field this version does not define: {path}."}}"#
        )
    };
    assert_eq!(
        error_text(changed(r#""divisions":[5,6]"#, r#""divisions":[5,6],"bogus":true"#).as_bytes()),
        unknown("bogus")
    );
    assert_eq!(
        error_text(changed(r#""note":"quarter""#, r#""note":"quarter","bogus":1"#).as_bytes()),
        unknown("tempo.bogus")
    );
    assert_eq!(
        error_text(changed(r#""denominator":4"#, r#""denominator":4,"bogus":1"#).as_bytes()),
        unknown("meter.bogus")
    );
    // Unknown fields are judged before field shape: the missing tempo is not reported.
    assert_eq!(
        error_text(br#"{"version":"0.1","bogus":1}"#),
        unknown("bogus")
    );
}

#[test]
fn decoder_reports_the_first_missing_field_in_the_fixed_order() {
    let required = |path: &str| {
        format!(
            r#"{{"kind":"error","version":"0.1","code":"invalid-field","field":"{path}","rule":"required","message":"The request has no {path}."}}"#
        )
    };
    // The contract's own example: only the version is present.
    assert_eq!(error_text(br#"{"version":"0.1"}"#), required("tempo"));
    for (remove, path) in [
        (r#""tempo":{"value":"120","note":"quarter"},"#, "tempo"),
        (r#""value":"120","#, "tempo.value"),
        (r#","note":"quarter""#, "tempo.note"),
        (r#""meter":{"numerator":4,"denominator":4},"#, "meter"),
        (r#""numerator":4,"#, "meter.numerator"),
        (r#","denominator":4"#, "meter.denominator"),
        (r#""beatGrouping":[1,1,1,1],"#, "beatGrouping"),
        (r#""sampleRate":48000,"#, "sampleRate"),
        (r#""startBar":1,"#, "startBar"),
        (r#""barCount":1,"#, "barCount"),
        (r#","divisions":[5,6]"#, "divisions"),
    ] {
        let text = changed(remove, "");
        assert_eq!(
            error_text(text.as_bytes()),
            required(path),
            "without {remove}"
        );
    }
    // Two problems: the earlier field in the fixed order is the one reported.
    let two = ONE_BAR
        .replacen(r#""sampleRate":48000,"#, r#""sampleRate":"48000","#, 1)
        .replacen(r#""startBar":1,"#, "", 1);
    assert!(error_text(two.as_bytes()).contains(r#""field":"sampleRate""#));
}

#[test]
fn decoder_wrong_type_names_the_expected_and_sent_types_never_the_value() {
    let wrong = |path: &str, rule_message: &str| {
        format!(
            r#"{{"kind":"error","version":"0.1","code":"invalid-field","field":"{path}","rule":"wrong-type","message":"{rule_message}"}}"#
        )
    };
    let cases: [(&str, &str, &str, &str); 14] = [
        (
            r#""sampleRate":48000"#,
            r#""sampleRate":"48000""#,
            "sampleRate",
            "Sample rate must be a whole number, not text.",
        ),
        (
            r#""sampleRate":48000"#,
            r#""sampleRate":null"#,
            "sampleRate",
            "Sample rate must be a whole number, not nothing.",
        ),
        (
            r#""sampleRate":48000"#,
            r#""sampleRate":true"#,
            "sampleRate",
            "Sample rate must be a whole number, not true or false.",
        ),
        (
            r#""sampleRate":48000"#,
            r#""sampleRate":[1]"#,
            "sampleRate",
            "Sample rate must be a whole number, not a list.",
        ),
        (
            r#""startBar":1"#,
            r#""startBar":{}"#,
            "startBar",
            "Start bar must be a whole number, not an object.",
        ),
        (
            r#""value":"120""#,
            r#""value":120"#,
            "tempo.value",
            "Tempo value must be text, not a number.",
        ),
        (
            r#""note":"quarter""#,
            r#""note":["quarter"]"#,
            "tempo.note",
            "Tempo note must be text, not a list.",
        ),
        (
            r#""note":"quarter""#,
            r#""note":"quarter","dotted":"yes""#,
            "tempo.dotted",
            "Tempo dotted must be true or false, not text.",
        ),
        (
            r#""tempo":{"value":"120","note":"quarter"}"#,
            r#""tempo":"120""#,
            "tempo",
            "Tempo must be an object, not text.",
        ),
        (
            r#""meter":{"numerator":4,"denominator":4}"#,
            r#""meter":[]"#,
            "meter",
            "Meter must be an object, not a list.",
        ),
        (
            r#""beatGrouping":[1,1,1,1]"#,
            r#""beatGrouping":4"#,
            "beatGrouping",
            "Beat grouping must be a list, not a number.",
        ),
        (
            r#""beatGrouping":[1,1,1,1]"#,
            r#""beatGrouping":[1,"1",1,1]"#,
            "beatGrouping[1]",
            "Beat grouping[1] must be a whole number, not text.",
        ),
        (
            r#""divisions":[5,6]"#,
            r#""divisions":[5,null]"#,
            "divisions[1]",
            "Divisions[1] must be a whole number, not nothing.",
        ),
        (
            r#""divisions":[5,6]"#,
            r#""divisions":[5,6],"frameRounding":1"#,
            "frameRounding",
            "Frame rounding must be text, not a number.",
        ),
    ];
    for (from, to, path, message) in cases {
        assert_eq!(
            error_text(changed(from, to).as_bytes()),
            wrong(path, message),
            "{to}"
        );
    }
}

#[test]
fn decoder_checks_integer_spelling_before_any_conversion() {
    let spelled = |path: &str, field: &str| {
        format!(
            r#"{{"kind":"error","version":"0.1","code":"invalid-field","field":"{path}","rule":"whole-number","message":"{field} must be written as a whole number, such as 48000."}}"#
        )
    };
    // 1.0 and 1e0 fail whatever their value (BR1.5); so do other spellings.
    for token in [
        "48000.0", "1.0", "1e0", "1E0", "4.8e4", "-1.5", "0.0", "1e-0",
    ] {
        assert_eq!(
            error_text(
                changed(r#""sampleRate":48000"#, &format!(r#""sampleRate":{token}"#)).as_bytes()
            ),
            spelled("sampleRate", "Sample rate"),
            "{token}"
        );
    }
    assert_eq!(
        error_text(changed(r#""startBar":1"#, r#""startBar":1.0"#).as_bytes()),
        spelled("startBar", "Start bar")
    );
    assert_eq!(
        error_text(changed(r#""barCount":1"#, r#""barCount":1e0"#).as_bytes()),
        spelled("barCount", "Bar count")
    );
    assert_eq!(
        error_text(changed(r#""numerator":4"#, r#""numerator":4.0"#).as_bytes()),
        spelled("meter.numerator", "Meter numerator")
    );
    assert_eq!(
        error_text(changed(r#""divisions":[5,6]"#, r#""divisions":[5,6.0]"#).as_bytes()),
        spelled("divisions[1]", "Divisions[1]")
    );
    assert_eq!(
        error_text(
            changed(
                r#""beatGrouping":[1,1,1,1]"#,
                r#""beatGrouping":[1e0,1,1,1]"#
            )
            .as_bytes()
        ),
        spelled("beatGrouping[0]", "Beat grouping[0]")
    );
}

#[test]
fn decoder_keeps_large_integers_exactly_until_their_limit_is_checked() {
    let request = decode_ok(&changed(
        r#""sampleRate":48000"#,
        r#""sampleRate":99999999999999999999999"#,
    ));
    // Too large for any native integer, kept exactly (BR1.5, CQ19).
    assert_eq!(request.sample_rate.to_u64(), None);
    assert_eq!(
        request.sample_rate.to_i128(),
        Some(99_999_999_999_999_999_999_999)
    );
    assert_eq!(request.sample_rate.to_string(), "99999999999999999999999");
    let huge = "9".repeat(5_000);
    let request = decode_ok(&changed(
        r#""startBar":1"#,
        &format!(r#""startBar":{huge}"#),
    ));
    assert_eq!(request.start_bar.to_string(), huge);
    assert_eq!(request.start_bar.to_i128(), None);
    // Negative and zero spell as whole numbers too; their limits are judged later.
    let request = decode_ok(&changed(r#""barCount":1"#, r#""barCount":-0"#));
    assert_eq!(request.bar_count.to_u64(), Some(0));
    let request = decode_ok(&changed(r#""barCount":1"#, r#""barCount":-7"#));
    assert_eq!(request.bar_count.to_i128(), Some(-7));
    assert_eq!(request.bar_count.to_u64(), None);
}

#[test]
fn decoder_preserves_the_tempo_text_and_the_supplied_division_count() {
    // The two U1 regressions need exactly what was supplied (BR1.6).
    for tempo in ["0000000120", "120.0", "abc", " 120", "1e2", ""] {
        let request = decode_ok(&changed(
            r#""value":"120""#,
            &format!(r#""value":"{tempo}""#),
        ));
        assert_eq!(request.tempo.value, tempo);
    }
    let sixty_five = vec!["5", "6"]
        .into_iter()
        .cycle()
        .take(65)
        .collect::<Vec<_>>()
        .join(",");
    let request = decode_ok(&changed(
        r#""divisions":[5,6]"#,
        &format!(r#""divisions":[{sixty_five}]"#),
    ));
    assert_eq!(request.divisions.len(), 65);
    assert_eq!(decode_ok(ONE_BAR).divisions.len(), 2);
}

#[test]
fn decoder_round_trips_a_request() {
    for text in [
        ONE_BAR.to_owned(),
        changed(
            r#""sampleRate":48000"#,
            r#""sampleRate":99999999999999999999999"#,
        ),
        changed(r#""note":"quarter""#, r#""note":"half","dotted":true"#),
        ONE_BAR.replace(
            r#""divisions":[5,6]"#,
            r#""divisions":[],"frameRounding":"nearest""#,
        ),
    ] {
        let request = decode_ok(&text);
        let encoded = encode_request(&request);
        assert_eq!(decode_ok(&encoded), request, "{text}");
    }
    // The encoder writes exactly the request's own spelling of the tempo and integers.
    assert_eq!(encode_request(&decode_ok(ONE_BAR)), ONE_BAR);
    let with_quotes = changed(r#""value":"120""#, r#""value":"12\"0""#);
    assert_eq!(decode_ok(&with_quotes).tempo.value, "12\"0");
    assert_eq!(
        decode_ok(&encode_request(&decode_ok(&with_quotes)))
            .tempo
            .value,
        "12\"0"
    );
}

#[test]
fn contract_whole_numbers_are_exact_at_any_size() {
    assert_eq!(WholeNumber::parse("0"), Some(WholeNumber::from(0_u64)));
    assert_eq!(WholeNumber::parse("-0"), Some(WholeNumber::from(0_u64)));
    assert_eq!(
        WholeNumber::parse("007").map(|n| n.to_string()),
        Some("7".to_owned())
    );
    assert_eq!(WholeNumber::parse(""), None);
    assert_eq!(WholeNumber::parse("-"), None);
    assert_eq!(WholeNumber::parse("1.0"), None);
    assert_eq!(WholeNumber::parse("1e0"), None);
    assert_eq!(WholeNumber::parse("+1"), None);
    assert_eq!(WholeNumber::from(u64::MAX).to_u64(), Some(u64::MAX));
    assert_eq!(WholeNumber::from(48_000_u64).to_string(), "48000");
    assert_eq!(
        WholeNumber::parse("-170141183460469231731687303715884105728").and_then(|n| n.to_i128()),
        Some(i128::MIN)
    );
    assert!(
        WholeNumber::parse("170141183460469231731687303715884105728")
            .is_some_and(|n| n.to_i128().is_none())
    );
}

#[test]
fn contract_version_is_major_dot_minor_and_only_0_1_to_0_4_are_supported() {
    assert!(ContractVersion::parse("0.1").is_some_and(|v| v.is_supported()));
    assert!(ContractVersion::parse("0.2").is_some_and(|v| v.is_supported()));
    assert!(ContractVersion::parse("0.3").is_some_and(|v| v.is_supported()));
    assert!(ContractVersion::parse("0.4").is_some_and(|v| v.is_supported()));
    assert!(ContractVersion::parse("0.5").is_some_and(|v| v.is_supported()));
    assert!(ContractVersion::parse("0.8").is_some_and(|v| v.is_supported()));
    assert!(ContractVersion::parse("0.9").is_some_and(|v| !v.is_supported()));
    assert!(ContractVersion::parse("99.0").is_some_and(|v| !v.is_supported()));
    assert!(ContractVersion::parse("99999999999999999999.0").is_some_and(|v| !v.is_supported()));
    for bad in ["99", "v1", "0.1.0", "", "0.", ".1", "0.-1", "a.b"] {
        assert_eq!(ContractVersion::parse(bad), None, "{bad:?}");
    }
    assert_eq!(ContractVersion::current().as_str(), "0.1");
}

#[test]
fn contract_error_wording_for_every_case_u1_can_produce() {
    let cases: [(ContractError, ErrorCode, &str, &str); 8] = [
        (
            ContractError::engine_failure(),
            ErrorCode::InternalFailure,
            "engine-failure",
            "The engine failed. Try again.",
        ),
        (
            ContractError::wasm_start_failure(),
            ErrorCode::InternalFailure,
            "wasm-start-failure",
            "The engine could not start in the browser. Reload the page to try again.",
        ),
        (
            ContractError::not_yet_supported(),
            ErrorCode::NotYetSupported,
            "first-slice-subset",
            "This build supports only 120 quarter-note BPM, 4/4 and 48000 Hz from bar 1 with the first-slice division sets.",
        ),
        (
            ContractError::unrepresentable_value(),
            ErrorCode::UnrepresentableValue,
            "exact-value-bound",
            "A required exact value is too large to represent.",
        ),
        (
            ContractError::empty_input(),
            ErrorCode::MalformedRequest,
            "empty-input",
            "The request is empty. Send one JSON request.",
        ),
        (
            ContractError::not_utf8(),
            ErrorCode::MalformedRequest,
            "not-utf-8",
            "The request is not valid UTF-8 text.",
        ),
        (
            ContractError::not_json(),
            ErrorCode::MalformedRequest,
            "not-json",
            "The request is not valid JSON.",
        ),
        (
            ContractError::not_an_object(),
            ErrorCode::MalformedRequest,
            "not-an-object",
            "The request must be one JSON object.",
        ),
    ];
    for (error, code, rule, message) in cases {
        assert_eq!(error.code, code);
        assert_eq!(error.rule.as_deref(), Some(rule));
        assert_eq!(error.message, message);
        assert_eq!(error.version, "0.1");
    }
    let tempo_whole = ContractError::tempo_whole_digits();
    assert_eq!(tempo_whole.code, ErrorCode::LimitExceeded);
    assert_eq!(tempo_whole.field.as_deref(), Some("tempo.value"));
    assert_eq!(
        tempo_whole.message,
        "Tempo has more than 6 digits before the decimal point."
    );
    assert_eq!(
        encode_error(&tempo_whole),
        r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"tempo.value","limit":{"name":"tempo-whole-digits","value":"6"},"message":"Tempo has more than 6 digits before the decimal point."}"#
    );
    assert_eq!(
        encode_error(&ContractError::tempo_decimal_digits()),
        r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"tempo.value","limit":{"name":"tempo-decimal-digits","value":"6"},"message":"Tempo has more than 6 digits after the decimal point."}"#
    );
    assert_eq!(
        encode_error(&ContractError::divisions_per_request()),
        r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"divisions","limit":{"name":"divisions-per-request","value":"64"},"message":"The request lists more than 64 divisions."}"#
    );
    assert_eq!(
        encode_error(&ContractError::unrepresentable_value()),
        r#"{"kind":"error","version":"0.1","code":"unrepresentable-value","rule":"exact-value-bound","limit":{"name":"exact-integer-magnitude","value":"170141183460469231731687303715884105727"},"message":"A required exact value is too large to represent."}"#
    );
    assert_eq!(
        encode_error(&ContractError::not_yet_supported()),
        r#"{"kind":"error","version":"0.1","code":"not-yet-supported","rule":"first-slice-subset","message":"This build supports only 120 quarter-note BPM, 4/4 and 48000 Hz from bar 1 with the first-slice division sets."}"#
    );
    assert_eq!(
        encode_error(&ContractError::wasm_start_failure()),
        r#"{"kind":"error","version":"0.1","code":"internal-failure","rule":"wasm-start-failure","message":"The engine could not start in the browser. Reload the page to try again."}"#
    );
}

#[test]
fn contract_messages_and_results_round_trip_through_their_text() {
    let error = ContractError::duplicate_key("a\"b");
    assert_eq!(error.message, "The request repeats the key a\"b.");
    let text = encode_error(&error);
    assert_eq!(decode_outcome(&text), Ok(Outcome::Error(error.clone())));
    assert_eq!(encode_outcome(&Err(error)), text);

    let result_text = r#"{"kind":"grid-result","version":"0.1","range":{"startBar":1,"barCount":1,"firstFrame":"0","endFrameExclusive":"96000","frameCount":"96000"},"bars":[{"bar":1,"start":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"end":{"frame":"96000","remainder":{"numerator":"0","denominator":"1"},"nearestFrame":"96000"},"beatSpans":[{"span":1,"start":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"end":{"frame":"24000","remainder":{"numerator":"0","denominator":"1"}}}]}],"positions":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"1","denominator":"5"}},"time":{"frame":"4800","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"1","denominator":"10"},"frames":["4800"],"nearestFrame":"4800","divisions":[5]}],"unavailableSpans":[{"division":24001,"span":1,"reason":"step-shorter-than-one-frame","framesPerStep":{"numerator":"24000","denominator":"24001"}}]}"#;
    let Ok(Outcome::GridResult(result)) = decode_outcome(result_text) else {
        panic!("the result text must decode as a grid result");
    };
    assert_eq!(result.positions.len(), 1);
    assert_eq!(result.positions[0].nearest_frame.as_deref(), Some("4800"));
    assert_eq!(
        encode_result(&result),
        result_text,
        "field order is the contract's"
    );
    assert_eq!(encode_outcome(&Ok(result.clone())), result_text);

    // Callers ignore result fields they do not know (BR1.4, FR5.2).
    let with_extra = result_text.replacen(
        r#""kind":"grid-result","#,
        r#""kind":"grid-result","future":1,"#,
        1,
    );
    assert_eq!(decode_outcome(&with_extra), Ok(Outcome::GridResult(result)));
    assert!(decode_outcome(r#"{"kind":"other"}"#).is_err());
    assert!(decode_outcome("not json").is_err());
}

#[test]
fn contract_limits_are_the_documented_values() {
    assert_eq!(limits::REQUEST_BYTES, 1_048_576);
    assert_eq!(limits::TEMPO_WHOLE_DIGITS, 6);
    assert_eq!(limits::TEMPO_DECIMAL_DIGITS, 6);
    assert_eq!(limits::DIVISIONS_PER_REQUEST, 64);
    assert_eq!(limits::SAMPLE_RATE, 1_000_000);
    assert_eq!(limits::START_BAR, 1_000_000);
    assert_eq!(limits::BAR_COUNT, 10_000);
    assert_eq!(limits::DIVISION, 1_000_000);
    assert_eq!(limits::POSITIONS, 200_000);
    assert_eq!(
        limits::EXACT_INTEGER_MAGNITUDE,
        "170141183460469231731687303715884105727"
    );
}

#[test]
fn decoder_reads_a_0_3_grid_request_like_a_0_2_one_and_lists_four_versions_when_it_refuses() {
    // A 0.3 grid request is the 0.1 request with the version "0.3": the same
    // typed request, with the version it named.
    let zero_three = changed(r#""version":"0.1""#, r#""version":"0.3""#);
    let request = decode_ok(&zero_three);
    assert_eq!(request.version.as_str(), "0.3");
    let zero_one = decode_ok(ONE_BAR);
    assert_eq!(
        GridRequest {
            version: ContractVersion::current(),
            ..request
        },
        zero_one
    );
    // Every well-formed version this build does not support gets the same list,
    // with the envelope version 0.1 and what was asked in `requestedVersion`.
    for requested in ["0.9", "1.0", "99.0"] {
        let text = changed(r#""version":"0.1""#, &format!(r#""version":"{requested}""#));
        assert_eq!(
            error_text(text.as_bytes()),
            format!(
                r#"{{"kind":"error","version":"0.1","requestedVersion":"{requested}","code":"unsupported-version","message":"Contract version {requested} is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}}"#
            ),
            "{requested}"
        );
    }
}

#[test]
fn decoder_reads_a_0_4_grid_request_like_a_0_3_one() {
    // A 0.4 grid request is the 0.3 request with the version "0.4": the same
    // typed request, with the version it named, and a request that names no
    // operation is a grid request.
    let zero_four = changed(r#""version":"0.1""#, r#""version":"0.4""#);
    let request = decode_ok(&zero_four);
    assert_eq!(request.version.as_str(), "0.4");
    assert_eq!(
        GridRequest {
            version: ContractVersion::current(),
            ..request
        },
        decode_ok(ONE_BAR)
    );
}
