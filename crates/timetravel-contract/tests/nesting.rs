//! Tests for the JSON nesting-depth limit of the shared decoder (BR1.1 to BR1.5,
//! NFR10.7, NFR10.8). Written before the behaviour.
//!
//! The rule under test: depth is the number of objects and arrays open at the
//! same time. The request's own top-level object is level 1, each object or
//! array inside another adds 1, and scalars add none. At most 64 levels are
//! accepted; level 65 is `limit-exceeded` (`json-nesting-depth`, limit 64). A
//! document that is not valid JSON is `not-json` however deep it is, and valid
//! JSON is never called `not-json` because of its depth.

use timetravel_contract::limits;
use timetravel_contract::{ContractError, ErrorCode, decode_request, encode_error};

const ONE_BAR: &str = r#"{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}"#;

const LIMIT_TEXT: &str = r#"{"kind":"error","version":"0.1","code":"limit-exceeded","limit":{"name":"json-nesting-depth","value":"64"},"message":"The request is nested more than 64 levels deep."}"#;

fn error_text(input: &str) -> String {
    match decode_request(input.as_bytes()) {
        Ok(request) => panic!("expected an error, decoded {request:?}"),
        Err(error) => encode_error(&error),
    }
}

/// `levels` nested arrays around `inner`.
fn arrays(levels: usize, inner: &str) -> String {
    format!("{}{inner}{}", "[".repeat(levels), "]".repeat(levels))
}

/// `levels` nested single-key objects around `inner`.
fn objects(levels: usize, inner: &str) -> String {
    format!("{}{inner}{}", r#"{"a":"#.repeat(levels), "}".repeat(levels))
}

/// The one-bar request with `value` placed under an extra root field `x`; the
/// request's own object is level 1, so `value` may hold `levels - 1` more.
fn under_unknown_field(value: &str) -> String {
    format!(r#"{{"version":"0.1","x":{value}}}"#)
}

#[test]
fn nesting_the_limit_is_64_levels_with_a_stable_name() {
    assert_eq!(limits::JSON_NESTING_DEPTH, 64);
    let error = ContractError::json_nesting_depth();
    assert_eq!(error.code, ErrorCode::LimitExceeded);
    assert_eq!(error.field, None, "a document-level limit names no field");
    assert_eq!(error.rule, None);
    assert_eq!(
        error.message,
        "The request is nested more than 64 levels deep."
    );
    let limit = error.limit.as_ref().expect("a limit");
    assert_eq!(limit.name, "json-nesting-depth");
    assert_eq!(limit.value, "64");
    assert_eq!(encode_error(&error), LIMIT_TEXT);
}

#[test]
fn nesting_exactly_64_levels_is_not_a_depth_error_and_65_is() {
    // The root object is level 1, so 63 arrays inside it make 64 levels.
    let at_limit = under_unknown_field(&arrays(63, "1"));
    let text = error_text(&at_limit);
    assert!(text.contains(r#""rule":"unknown-field""#), "{text}");
    assert!(text.contains(r#""field":"x""#), "{text}");

    // One more array makes 65 levels.
    let over = under_unknown_field(&arrays(64, "1"));
    assert_eq!(error_text(&over), LIMIT_TEXT);
}

#[test]
fn nesting_a_bare_deep_document_is_counted_from_its_root() {
    // A bare array is level 1 for its outermost bracket: 64 brackets is at the
    // limit (and then fails for its own reason, the root is not an object).
    let text = error_text(&arrays(64, "1"));
    assert!(text.contains(r#""rule":"not-an-object""#), "{text}");
    assert_eq!(error_text(&arrays(65, "1")), LIMIT_TEXT);

    // Objects count the same way, and a scalar adds no level.
    let at_limit = error_text(&objects(64, "1"));
    assert!(at_limit.contains(r#""rule":"required""#), "{at_limit}");
    assert!(at_limit.contains(r#""field":"version""#), "{at_limit}");
    assert_eq!(error_text(&objects(65, "1")), LIMIT_TEXT);

    // Empty containers still count as a level.
    assert_eq!(error_text(&arrays(65, "")), LIMIT_TEXT);
    assert!(error_text(&arrays(64, "")).contains(r#""rule":"not-an-object""#));
    // Mixed objects and arrays count together.
    let mixed_over = format!("{}1{}", r#"[{"a":"#.repeat(33), "}]".repeat(33));
    assert_eq!(error_text(&mixed_over), LIMIT_TEXT);
}

#[test]
fn nesting_in_a_field_position_the_request_reads_reaches_the_depth_check_first() {
    // 63 arrays in `divisions`, with the root that is 64 levels: the depth
    // check passes and the field then fails for its own reason (a list where a
    // whole number was expected).
    let at_limit = ONE_BAR.replacen("[5,6]", &arrays(63, "5"), 1);
    let text = error_text(&at_limit);
    assert!(text.contains(r#""rule":"wrong-type""#), "{text}");
    assert!(text.contains(r#""field":"divisions[0]""#), "{text}");

    // One level more is refused before any field is read.
    let over = ONE_BAR.replacen("[5,6]", &arrays(64, "5"), 1);
    assert_eq!(error_text(&over), LIMIT_TEXT);

    // A too-deep value hides no earlier problem: the depth limit is a property
    // of the whole document, so it comes before the version is read.
    let wrong_version = under_unknown_field(&arrays(64, "1")).replacen("0.1", "99.0", 1);
    assert_eq!(error_text(&wrong_version), LIMIT_TEXT);
}

#[test]
fn nesting_very_deep_valid_input_is_a_limit_error_and_never_crashes() {
    // The largest document the size limit lets through that is nothing but depth.
    let at_size_cap = arrays(limits::REQUEST_BYTES / 2, "");
    assert_eq!(at_size_cap.len(), limits::REQUEST_BYTES);
    assert_eq!(error_text(&at_size_cap), LIMIT_TEXT);
    for deep in [
        arrays(100_000, "1"),
        objects(100_000, "1"),
        under_unknown_field(&arrays(100_000, "1")),
        // The brackets are inside strings and escapes, which count for nothing.
        format!(r#"{{"x":{}}}"#, arrays(70, r#""][\"[""#)),
    ] {
        assert_eq!(error_text(&deep), LIMIT_TEXT);
    }
}

#[test]
fn nesting_deep_invalid_json_is_not_json() {
    let not_json = |input: &str| {
        let text = error_text(input);
        assert!(
            text.contains(r#""rule":"not-json""#),
            "expected not-json for a {}-byte input, got {text}",
            input.len()
        );
    };
    // A stray character at the bottom of 100 levels.
    not_json(&arrays(100, "x"));
    // Never closed, at 100 and at 100,000 levels.
    not_json(&"[".repeat(100));
    not_json(&"[".repeat(100_000));
    not_json(&r#"{"a":"#.repeat(100_000));
    // Closed with the wrong bracket, or one bracket too many or too few.
    not_json(&format!("{}1{}", "[".repeat(100), "}".repeat(100)));
    not_json(&format!("{}1{}", "[".repeat(100), "]".repeat(101)));
    not_json(&format!("{}1{}", "[".repeat(100), "]".repeat(99)));
    // Anything after the document, a trailing comma, a missing colon.
    not_json(&format!("{} x", arrays(100, "1")));
    not_json(&format!("{}1,{}", "[".repeat(100), "]".repeat(100)));
    not_json(&format!(r#"{{"a" 1,"b":{}}}"#, arrays(100, "1")));
    // Deep and invalid inside a request-shaped object.
    not_json(&under_unknown_field(&arrays(100, "01")));
}

#[test]
fn nesting_a_repeated_key_is_found_within_the_limit_and_not_judged_beyond_it() {
    // Within the limit the repeat is reported as before.
    let at_limit = format!(r#"{{"a":1,"a":2,"b":{}}}"#, arrays(62, "1"));
    let text = error_text(&at_limit);
    assert!(text.contains(r#""rule":"duplicate-key""#), "{text}");
    // Beyond the limit the document is refused for its depth first: the
    // decoder never builds a tree it has refused as too deep.
    let over = format!(r#"{{"a":1,"a":2,"b":{}}}"#, arrays(64, "1"));
    assert_eq!(error_text(&over), LIMIT_TEXT);
    // A repeat inside the too-deep part makes no difference.
    let inside = format!(r#"{{"b":{}}}"#, arrays(70, r#"{"x":1,"x":2}"#));
    assert_eq!(error_text(&inside), LIMIT_TEXT);
}

#[test]
fn nesting_brackets_inside_strings_are_not_levels() {
    let brackets = "[".repeat(5_000);
    let text = error_text(&under_unknown_field(&format!(r#""{brackets}""#)));
    assert!(text.contains(r#""rule":"unknown-field""#), "{text}");
    // An escaped quote does not end the string, so the brackets after it are
    // still inside it.
    let escaped = error_text(&under_unknown_field(&format!(r#""\"{brackets}""#)));
    assert!(escaped.contains(r#""rule":"unknown-field""#), "{escaped}");
    // A key may hold them too.
    let key = format!(r#"{{"version":"0.1","{brackets}":1}}"#);
    assert!(error_text(&key).contains(r#""rule":"unknown-field""#));
}

#[test]
fn nesting_the_earlier_checks_still_come_first() {
    // Size, then UTF-8, then validity, then depth.
    let mut oversized = arrays(65, "1").into_bytes();
    oversized.resize(limits::REQUEST_BYTES + 1, b' ');
    let size = match decode_request(&oversized) {
        Ok(_) => panic!("an error"),
        Err(error) => encode_error(&error),
    };
    assert!(size.contains(r#""name":"request-bytes""#), "{size}");

    let mut not_utf8 = arrays(65, "1").into_bytes();
    not_utf8.push(0xff);
    let utf8 = match decode_request(&not_utf8) {
        Ok(_) => panic!("an error"),
        Err(error) => encode_error(&error),
    };
    assert!(utf8.contains(r#""rule":"not-utf-8""#), "{utf8}");

    // Empty input is still empty input.
    let empty = match decode_request(b"") {
        Ok(_) => panic!("an error"),
        Err(error) => encode_error(&error),
    };
    assert!(empty.contains(r#""rule":"empty-input""#), "{empty}");
}

/// Deep documents are judged by the decoder's own iterative reader, because
/// `serde_json` refuses to read past 128 levels. For anything it can read, the
/// two must agree: wrap each snippet in 70 levels (beyond the limit) and the
/// answer must be `limit-exceeded` exactly when `serde_json` calls the snippet
/// valid JSON, and `not-json` otherwise.
#[test]
fn nesting_the_deep_reader_agrees_with_serde_json_on_what_is_valid() {
    let snippets = [
        // numbers
        "0",
        "-0",
        "1",
        "-1",
        "10",
        "0.5",
        "-0.5e+3",
        "1E5",
        "1e-5",
        "01",
        "-",
        "-01",
        "1.",
        ".5",
        "1e",
        "1e+",
        "+1",
        "0x1",
        "1.5.5",
        "--1",
        "00",
        "1e300",
        "123456789012345678901234567890",
        // strings
        r#""""#,
        r#""a""#,
        r#""\u00e9""#,
        r#""\ud83d\ude00""#,
        r#""\ud83d""#,
        r#""\ude00""#,
        r#""\ud83dx""#,
        r#""\ud83d\u0041""#,
        r#""\x""#,
        r#""\u00""#,
        r#""\u00G0""#,
        r#""\""#,
        r#""\\""#,
        r#""\/""#,
        r#""\b\f\n\r\t""#,
        "\"a\nb\"",
        "\"a\tb\"",
        "\"a\u{7f}b\"",
        "\"é\"",
        "\"unterminated",
        "'a'",
        // literals
        "true",
        "false",
        "null",
        "tru",
        "nul",
        "True",
        "NULL",
        "truee",
        "NaN",
        "Infinity",
        // containers
        "{}",
        "[]",
        r#"{"a":1}"#,
        r#"{"a":1,}"#,
        r#"{"a" 1}"#,
        r#"{a:1}"#,
        r#"{1:1}"#,
        "{,}",
        "[,]",
        "[1,]",
        "[,1]",
        "[1 2]",
        "[1,2]",
        "[ 1 , 2 ]",
        r#"{"a":[1,{"b":null}]}"#,
        "{",
        "[",
        "}",
        "]",
        r#"{"a":}"#,
        r#"{"a"}"#,
        r#"{"a":1 "b":2}"#,
        // whitespace
        "",
        " ",
        " 1 ",
        "\t1\r\n",
        "\u{b}1",
        "\u{c}1",
        "\u{a0}1",
        "\u{feff}1",
        "1 2",
        "1,2",
    ];
    for snippet in snippets {
        let wrapped = format!("{}{snippet}{}", "[".repeat(70), "]".repeat(70));
        // `serde_json` can judge a 70-level document (inside its own limit of
        // 128), so it is the reference for the wrapped text.
        let valid = serde_json::from_str::<serde_json::Value>(&wrapped).is_ok();
        let text = error_text(&wrapped);
        if valid {
            assert_eq!(text, LIMIT_TEXT, "valid but deep: {snippet:?}");
        } else {
            assert!(
                text.contains(r#""rule":"not-json""#),
                "invalid and deep: {snippet:?} gave {text}"
            );
        }
    }
}

/// The same agreement over every short text in a small alphabet, at depth 70.
#[test]
fn nesting_the_deep_reader_agrees_with_serde_json_on_every_short_text() {
    const ALPHABET: [&str; 15] = [
        "{", "}", "[", "]", "\"", ":", ",", "0", "-", ".", "e", "t", "\\", "u", " ",
    ];
    fn check(text: &str) {
        let wrapped = format!("{}{text}{}", "[".repeat(70), "]".repeat(70));
        let valid = serde_json::from_str::<serde_json::Value>(&wrapped).is_ok();
        let answer = error_text(&wrapped);
        if valid {
            assert_eq!(answer, LIMIT_TEXT, "valid but deep: {text:?}");
        } else {
            assert!(
                answer.contains(r#""rule":"not-json""#),
                "invalid and deep: {text:?} gave {answer}"
            );
        }
    }
    fn extend(prefix: &mut String, remaining: usize) {
        check(prefix);
        if remaining == 0 {
            return;
        }
        for piece in ALPHABET {
            prefix.push_str(piece);
            extend(prefix, remaining - 1);
            prefix.truncate(prefix.len() - piece.len());
        }
    }
    extend(&mut String::new(), 4);
}
