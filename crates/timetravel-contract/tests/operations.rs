//! Tests for contract 0.2 at the contract layer: the operation envelope
//! (step 3b), the `resolve` and `reexpress` request shapes, the order of the
//! decoder's checks, the version an error carries (D2) and the three result
//! kinds. Written before the behaviour.
//!
//! The decoder checks steps 1 to 5 only. The counts of `points` and
//! `sampleRates`, the ranges of bar, span and fraction, a zero denominator and
//! a component above 2^127 - 1 are step 6 value checks that `EngineApi` owns, so
//! these tests show that the decoder KEEPS such values and does not refuse them.

use std::fs;

use timetravel_contract::fixtures::{
    OperationExample, parse_operation_example, parse_raw_input_case,
};
use timetravel_contract::{
    Answer, AnswerOutcome, AnyRequest, ContractError, ContractVersion, CoordinateInput, ErrorCode,
    ExactText, Fraction, FractionInput, FramePosition, LATEST_VERSION, Operation, Position,
    RateEntry, ReexpressPoint, ReexpressResult, ReexpressedPoint, ResolveResult,
    SUPPORTED_VERSIONS, SignedExactText, UnavailableSpan, WholeNumber, decode_answer,
    decode_any_request, decode_request, encode_answer, encode_answer_outcome, encode_error,
    encode_result, limits,
};

const TIMELINE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
const GRID_TAIL: &str = r#""startBar":1,"barCount":1,"divisions":[5,6]"#;
const BOUND: &str = "170141183460469231731687303715884105727";
const ABOVE_BOUND: &str = "170141183460469231731687303715884105728";

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures");

fn coord(bar: &str, span: &str, numerator: &str, denominator: &str) -> String {
    format!(
        r#"{{"bar":{bar},"span":{span},"fraction":{{"numerator":{numerator},"denominator":{denominator}}}}}"#
    )
}

fn origin() -> String {
    coord("1", "1", r#""0""#, r#""1""#)
}

fn grid_doc(version: &str, operation: &str) -> String {
    format!(r#"{{"version":"{version}"{operation},{TIMELINE},{GRID_TAIL}}}"#)
}

fn resolve_doc(points: &str, extra: &str) -> String {
    format!(r#"{{"version":"0.2","operation":"resolve",{TIMELINE},"points":[{points}]{extra}}}"#)
}

fn reexpress_doc(points: &str, rates: &str, extra: &str) -> String {
    format!(
        r#"{{"version":"0.2","operation":"reexpress",{TIMELINE},"points":[{points}],"sampleRates":[{rates}]{extra}}}"#
    )
}

fn error_of(text: &str) -> ContractError {
    match decode_any_request(text.as_bytes()) {
        Ok(request) => panic!("expected an error, decoded {request:?}"),
        Err(error) => error,
    }
}

fn error_text(text: &str) -> String {
    encode_error(&error_of(text))
}

fn resolve_of(text: &str) -> timetravel_contract::ResolveRequest {
    match decode_any_request(text.as_bytes()) {
        Ok(AnyRequest::Resolve(request)) => request,
        other => panic!("expected a resolve request, got {other:?}"),
    }
}

fn reexpress_of(text: &str) -> timetravel_contract::ReexpressRequest {
    match decode_any_request(text.as_bytes()) {
        Ok(AnyRequest::Reexpress(request)) => request,
        other => panic!("expected a reexpress request, got {other:?}"),
    }
}

fn whole(value: u64) -> WholeNumber {
    WholeNumber::from(value)
}

fn exact(text: &str) -> ExactText {
    ExactText::parse(text).expect("canonical decimal text")
}

fn signed_exact(text: &str) -> SignedExactText {
    SignedExactText::parse(text).expect("canonical signed decimal text")
}

fn fraction_input(numerator: &str, denominator: &str) -> FractionInput {
    FractionInput {
        numerator: exact(numerator),
        denominator: exact(denominator),
    }
}

// ---------------------------------------------------------------------------
// The versions (D1, D2)
// ---------------------------------------------------------------------------

#[test]
fn versions_the_supported_set_is_0_1_to_0_8_and_0_1_stays_the_error_version() {
    assert_eq!(
        SUPPORTED_VERSIONS.as_slice(),
        ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]
    );
    assert_eq!(LATEST_VERSION, "0.8");
    assert_eq!(timetravel_contract::CURRENT_VERSION, "0.1");
    let zero_one = ContractVersion::parse("0.1").expect("0.1");
    let zero_two = ContractVersion::parse("0.2").expect("0.2");
    assert!(zero_one.is_supported() && zero_one.is_0_1());
    assert!(zero_two.is_supported() && !zero_two.is_0_1());
    assert_eq!(ContractVersion::current(), zero_one);
}

// ---------------------------------------------------------------------------
// Step 3b: the operation (D1)
// ---------------------------------------------------------------------------

#[test]
fn operation_omitted_means_grid_and_naming_grid_decodes_the_same_request() {
    let omitted = decode_any_request(grid_doc("0.2", "").as_bytes()).expect("a grid request");
    let named = decode_any_request(grid_doc("0.2", r#","operation":"grid""#).as_bytes())
        .expect("a named grid request");
    assert_eq!(omitted, named);
    let AnyRequest::Grid(grid) = omitted else {
        panic!("a grid request");
    };
    assert_eq!(grid.version.as_str(), "0.2");
    assert_eq!(grid.start_bar, whole(1));
    // The grid-only entry accepts both forms as well, with the same request.
    assert_eq!(
        decode_request(grid_doc("0.2", "").as_bytes()),
        Ok(grid.clone())
    );
    assert_eq!(
        decode_request(grid_doc("0.2", r#","operation":"grid""#).as_bytes()),
        Ok(grid.clone())
    );
    assert_eq!(AnyRequest::Grid(grid).version().as_str(), "0.2");
}

#[test]
fn operation_names_are_read_and_written_back() {
    assert_eq!(Operation::from_name("grid"), Some(Operation::Grid));
    assert_eq!(Operation::from_name("resolve"), Some(Operation::Resolve));
    assert_eq!(
        Operation::from_name("reexpress"),
        Some(Operation::Reexpress)
    );
    for bad in ["ramp", "Grid", "", " grid", "grid "] {
        assert_eq!(Operation::from_name(bad), None, "{bad:?}");
    }
    for operation in [
        Operation::Grid,
        Operation::Resolve,
        Operation::Reexpress,
        Operation::Locate,
        Operation::Offset,
    ] {
        assert_eq!(Operation::from_name(operation.as_str()), Some(operation));
    }
}

#[test]
fn operation_of_the_wrong_type_or_value_is_refused_at_step_3b_with_the_request_version() {
    let wrong_type = |sent: &str| {
        format!(
            r#"{{"kind":"error","version":"0.2","code":"invalid-field","field":"operation","rule":"wrong-type","message":"Operation must be text, not {sent}."}}"#
        )
    };
    for (value, sent) in [
        ("1", "a number"),
        ("null", "nothing"),
        ("true", "true or false"),
        ("[]", "a list"),
        ("{}", "an object"),
    ] {
        assert_eq!(
            error_text(&grid_doc("0.2", &format!(r#","operation":{value}"#))),
            wrong_type(sent),
            "{value}"
        );
    }
    let allowed_value = r#"{"kind":"error","version":"0.2","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve or reexpress."}"#;
    for value in ["locate", "Grid", "", "window"] {
        assert_eq!(
            error_text(&grid_doc("0.2", &format!(r#","operation":"{value}""#))),
            allowed_value,
            "{value:?}"
        );
    }
    // Step 3b comes before the unknown-field check and before any shape check.
    let text = format!(r#"{{"version":"0.2","operation":"locate","bogus":1,{TIMELINE}}}"#);
    assert_eq!(error_text(&text), allowed_value);
}

#[test]
fn operation_in_a_0_1_request_is_an_unknown_field_whatever_its_value() {
    let expected = r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"unknown-field","message":"The request has a field this version does not define: operation."}"#;
    for value in [r#""grid""#, r#""resolve""#, "1", "null"] {
        let text = grid_doc("0.1", &format!(r#","operation":{value}"#));
        assert_eq!(error_text(&text), expected, "{value}");
        assert_eq!(
            encode_error(&decode_request(text.as_bytes()).unwrap_err()),
            expected,
            "grid-only entry, {value}"
        );
    }
}

#[test]
fn the_grid_only_entry_refuses_the_other_operations_with_allowed_value_on_operation() {
    for text in [
        resolve_doc(&origin(), ""),
        reexpress_doc(r#"{"frame":"0"}"#, "44100", ""),
    ] {
        let error = decode_request(text.as_bytes()).expect_err("the grid-only entry");
        assert_eq!(error.code, ErrorCode::InvalidField);
        assert_eq!(error.field.as_deref(), Some("operation"));
        assert_eq!(error.rule.as_deref(), Some("allowed-value"));
        assert_eq!(error.version, "0.2");
    }
    // It stops at step 3b: a fault inside the other operation's fields is not
    // what it reports.
    let text = resolve_doc(r#"{"bar":1}"#, "");
    assert_eq!(
        decode_request(text.as_bytes()).unwrap_err().rule.as_deref(),
        Some("allowed-value")
    );
}

#[test]
fn a_0_1_request_decodes_the_same_through_both_entries() {
    let text = grid_doc("0.1", "");
    let any = decode_any_request(text.as_bytes()).expect("a 0.1 request");
    let grid = decode_request(text.as_bytes()).expect("a 0.1 request");
    assert_eq!(any, AnyRequest::Grid(grid.clone()));
    assert_eq!(grid.version.as_str(), "0.1");
    // The other operations are 0.2 only: in a 0.1 request they are the unknown
    // field `operation` (nothing else is read first).
    let text = format!(r#"{{"version":"0.1","operation":"resolve",{TIMELINE},"points":[]}}"#);
    assert_eq!(
        error_of(&text).field.as_deref(),
        Some("operation"),
        "0.1 has no operation"
    );
}

// ---------------------------------------------------------------------------
// Request shapes
// ---------------------------------------------------------------------------

#[test]
fn resolve_decodes_every_field_and_keeps_exact_text() {
    let points = format!(
        "{},{}",
        coord("1", "1", r#""2""#, r#""14""#),
        coord("1000000", "4", r#""0""#, r#""1""#)
    );
    let text = resolve_doc(&points, r#","divisions":[7,7,5],"frameRounding":"nearest""#);
    let request = resolve_of(&text);
    assert_eq!(request.version.as_str(), "0.2");
    assert_eq!(request.tempo.value, "120");
    assert_eq!(request.meter.numerator, whole(4));
    assert_eq!(request.beat_grouping, vec![whole(1); 4]);
    assert_eq!(request.sample_rate, whole(48_000));
    assert_eq!(
        request.points,
        vec![
            CoordinateInput {
                bar: whole(1),
                span: whole(1),
                fraction: fraction_input("2", "14"),
            },
            CoordinateInput {
                bar: whole(1_000_000),
                span: whole(4),
                fraction: fraction_input("0", "1"),
            },
        ],
        "an unreduced fraction is kept as written"
    );
    assert_eq!(request.divisions, vec![whole(7), whole(7), whole(5)]);
    assert_eq!(request.frame_rounding.as_deref(), Some("nearest"));
    // `divisions` and `frameRounding` are optional.
    let plain = resolve_of(&resolve_doc("", ""));
    assert!(plain.points.is_empty() && plain.divisions.is_empty());
    assert_eq!(plain.frame_rounding, None);
}

#[test]
fn reexpress_decodes_both_point_forms_and_the_rates() {
    let points = format!(
        r#"{{"coordinate":{}}},{{"frame":"1"}},{{"frame":"82687","remainder":{{"numerator":"2","denominator":"4"}}}}"#,
        coord("1", "2", r#""1""#, r#""7""#)
    );
    let request = reexpress_of(&reexpress_doc(
        &points,
        "44100,48000,44100",
        r#","frameRounding":"nearest""#,
    ));
    assert_eq!(
        request.sample_rates,
        vec![whole(44_100), whole(48_000), whole(44_100)]
    );
    assert_eq!(request.frame_rounding.as_deref(), Some("nearest"));
    assert_eq!(
        request.points,
        vec![
            ReexpressPoint::Coordinate(CoordinateInput {
                bar: whole(1),
                span: whole(2),
                fraction: fraction_input("1", "7"),
            }),
            ReexpressPoint::Frame {
                frame: signed_exact("1"),
                remainder: None,
            },
            ReexpressPoint::Frame {
                frame: signed_exact("82687"),
                remainder: Some(fraction_input("2", "4")),
            },
        ]
    );
    assert_eq!(request.sample_rate, whole(48_000));
}

#[test]
fn exact_text_accepts_only_canonical_decimal_text_and_knows_the_bound() {
    for good in [
        "0",
        "1",
        "10",
        "170141183460469231731687303715884105727",
        ABOVE_BOUND,
    ] {
        assert_eq!(
            ExactText::parse(good).as_ref().map(ExactText::as_str),
            Some(good)
        );
    }
    for bad in [
        "", "00", "01", "-1", "-0", "+1", "1.0", "1e3", " 1", "1 ", "0x1", "٣", "1_0",
    ] {
        assert_eq!(ExactText::parse(bad), None, "{bad:?}");
    }
    assert_eq!(BOUND, limits::EXACT_INTEGER_MAGNITUDE);
    for within in ["0", "9", BOUND, "99999999999999999999999999999999999999"] {
        assert!(!exact(within).exceeds_bound(), "{within}");
    }
    for beyond in [
        ABOVE_BOUND,
        "999999999999999999999999999999999999999",
        "1000000000000000000000000000000000000000",
    ] {
        assert!(exact(beyond).exceeds_bound(), "{beyond}");
    }
}

#[test]
fn exact_integers_must_be_canonical_text_at_the_component_path() {
    let decimal_text = |path: &str, label: &str| {
        format!(
            r#"{{"kind":"error","version":"0.2","code":"invalid-field","field":"{path}","rule":"decimal-text","message":"{label} must be written as digits with no sign and no leading zeros, such as 3 or 0."}}"#
        )
    };
    for spelling in [
        r#""01""#, r#""-1""#, r#""+1""#, r#""""#, r#""1.5""#, r#"" 1""#, r#""1e3""#,
    ] {
        assert_eq!(
            error_text(&resolve_doc(&coord("1", "1", spelling, r#""2""#), "")),
            decimal_text(
                "points[0].fraction.numerator",
                "Points[0] fraction numerator"
            ),
            "numerator {spelling}"
        );
        assert_eq!(
            error_text(&resolve_doc(&coord("1", "1", r#""1""#, spelling), "")),
            decimal_text(
                "points[0].fraction.denominator",
                "Points[0] fraction denominator"
            ),
            "denominator {spelling}"
        );
    }
    // A frame and a remainder in reexpress, and a coordinate nested in one.
    assert_eq!(
        error_text(&reexpress_doc(r#"{"frame":"01"}"#, "44100", "")),
        decimal_text("points[0].frame", "Points[0] frame")
    );
    assert_eq!(
        error_text(&reexpress_doc(
            r#"{"frame":"1"},{"frame":"1","remainder":{"numerator":"1","denominator":"-2"}}"#,
            "44100",
            ""
        )),
        decimal_text(
            "points[1].remainder.denominator",
            "Points[1] remainder denominator"
        )
    );
    assert_eq!(
        error_text(&reexpress_doc(
            &format!(
                r#"{{"coordinate":{}}}"#,
                coord("1", "1", r#""007""#, r#""9""#)
            ),
            "44100",
            ""
        )),
        decimal_text(
            "points[0].coordinate.fraction.numerator",
            "Points[0] coordinate fraction numerator"
        )
    );
    // A value that is not text is `wrong-type`, never `decimal-text`.
    for (value, sent) in [
        ("1", "a number"),
        ("null", "nothing"),
        ("true", "true or false"),
        ("[]", "a list"),
    ] {
        assert_eq!(
            error_text(&resolve_doc(&coord("1", "1", value, r#""2""#), "")),
            format!(
                r#"{{"kind":"error","version":"0.2","code":"invalid-field","field":"points[0].fraction.numerator","rule":"wrong-type","message":"Points[0] fraction numerator must be text, not {sent}."}}"#
            ),
            "{value}"
        );
    }
    // Canonical text of any length is read (it is judged at step 6).
    let long = "9".repeat(60);
    let request = resolve_of(&resolve_doc(
        &coord("1", "1", &format!("\"{long}\""), &format!("\"{long}\"")),
        "",
    ));
    assert_eq!(
        request
            .points
            .first()
            .map(|point| point.fraction.numerator.as_str()),
        Some(long.as_str())
    );
}

#[test]
fn integer_tokens_keep_the_whole_number_spelling_rule_in_the_new_fields() {
    let whole_number = |path: &str, label: &str| {
        format!(
            r#"{{"kind":"error","version":"0.2","code":"invalid-field","field":"{path}","rule":"whole-number","message":"{label} must be written as a whole number, such as 48000."}}"#
        )
    };
    assert_eq!(
        error_text(&resolve_doc(&coord("1.0", "1", r#""0""#, r#""1""#), "")),
        whole_number("points[0].bar", "Points[0] bar")
    );
    assert_eq!(
        error_text(&resolve_doc(&coord("1", "1e0", r#""0""#, r#""1""#), "")),
        whole_number("points[0].span", "Points[0] span")
    );
    assert_eq!(
        error_text(&reexpress_doc(r#"{"frame":"0"}"#, "44100,4.41e4", "")),
        whole_number("sampleRates[1]", "Sample rates[1]")
    );
    // Wrong types name the expected type and the one sent.
    assert_eq!(
        error_text(&reexpress_doc(r#"{"frame":"0"}"#, r#""44100""#, "")),
        r#"{"kind":"error","version":"0.2","code":"invalid-field","field":"sampleRates[0]","rule":"wrong-type","message":"Sample rates[0] must be a whole number, not text."}"#
    );
    assert_eq!(
        error_text(&resolve_doc("1", "")),
        r#"{"kind":"error","version":"0.2","code":"invalid-field","field":"points[0]","rule":"wrong-type","message":"Points[0] must be an object, not a number."}"#
    );
    let text = format!(r#"{{"version":"0.2","operation":"resolve",{TIMELINE},"points":{{}}}}"#);
    assert_eq!(
        error_text(&text),
        r#"{"kind":"error","version":"0.2","code":"invalid-field","field":"points","rule":"wrong-type","message":"Points must be a list, not an object."}"#
    );
}

#[test]
fn a_missing_field_of_the_operation_is_required_at_its_path() {
    let required = |path: &str| {
        format!(
            r#"{{"kind":"error","version":"0.2","code":"invalid-field","field":"{path}","rule":"required","message":"The request has no {path}."}}"#
        )
    };
    let no_points = format!(r#"{{"version":"0.2","operation":"resolve",{TIMELINE}}}"#);
    assert_eq!(error_text(&no_points), required("points"));
    let no_rates = format!(r#"{{"version":"0.2","operation":"reexpress",{TIMELINE},"points":[]}}"#);
    assert_eq!(error_text(&no_rates), required("sampleRates"));
    assert_eq!(
        error_text(&resolve_doc(r#"{"bar":1,"span":1}"#, "")),
        required("points[0].fraction")
    );
    assert_eq!(
        error_text(&resolve_doc(
            r#"{"bar":1,"span":1,"fraction":{"numerator":"1"}}"#,
            ""
        )),
        required("points[0].fraction.denominator")
    );
    // A timeline field is still judged first, in its fixed order.
    let text = r#"{"version":"0.2","operation":"resolve","tempo":{"value":"120","note":"quarter"},"points":[]}"#;
    assert_eq!(error_text(text), required("meter"));
}

#[test]
fn a_reexpress_point_needs_exactly_one_form_or_it_is_item_form_at_the_point() {
    let item_form = |index: usize| {
        format!(
            r#"{{"kind":"error","version":"0.2","code":"invalid-field","field":"points[{index}]","rule":"item-form","message":"Points[{index}] must have exactly one of coordinate and frame."}}"#
        )
    };
    let coordinate = format!(r#""coordinate":{}"#, origin());
    let remainder = r#""remainder":{"numerator":"1","denominator":"2"}"#;
    // Both, neither, a remainder with a coordinate, a remainder alone.
    let both = format!(r#"{{{coordinate},"frame":"0"}}"#);
    let neither = "{}".to_owned();
    let coordinate_remainder = format!(r#"{{{coordinate},{remainder}}}"#);
    let remainder_alone = format!(r#"{{{remainder}}}"#);
    let all_three = format!(r#"{{{coordinate},"frame":"0",{remainder}}}"#);
    for point in [
        &both,
        &neither,
        &coordinate_remainder,
        &remainder_alone,
        &all_three,
    ] {
        assert_eq!(
            error_text(&reexpress_doc(point, "44100", "")),
            item_form(0),
            "{point}"
        );
        // The index is the point's own.
        assert_eq!(
            error_text(&reexpress_doc(
                &format!(r#"{{"frame":"0"}},{point}"#),
                "44100",
                ""
            )),
            item_form(1),
            "{point} as points[1]"
        );
    }
    // The form is judged before the parts of the form: a bad part is not reached.
    let bad_part_and_both = r#"{"coordinate":{"bar":"x"},"frame":"0"}"#;
    assert_eq!(
        error_text(&reexpress_doc(bad_part_and_both, "44100", "")),
        item_form(0)
    );
    // A point that is not an object is `wrong-type`, not `item-form`.
    assert_eq!(
        error_of(&reexpress_doc(r#""frame""#, "44100", ""))
            .rule
            .as_deref(),
        Some("wrong-type")
    );
}

// ---------------------------------------------------------------------------
// Step 4: unknown fields, per operation, in the documented order
// ---------------------------------------------------------------------------

#[test]
fn unknown_fields_name_the_operation_in_resolve_and_reexpress_and_keep_the_0_1_wording_for_grid() {
    let unknown = |operation: &str, path: &str| {
        let who = if operation == "grid" {
            "this version".to_owned()
        } else {
            format!("the {operation} operation")
        };
        format!(
            r#"{{"kind":"error","version":"0.2","code":"invalid-field","field":"{path}","rule":"unknown-field","message":"The request has a field {who} does not define: {path}."}}"#
        )
    };
    // startBar, barCount and sampleRates do not belong to resolve; divisions
    // does not belong to reexpress; points belongs to neither grid.
    assert_eq!(
        error_text(&resolve_doc("", r#","startBar":1"#)),
        unknown("resolve", "startBar")
    );
    assert_eq!(
        error_text(&resolve_doc("", r#","sampleRates":[44100]"#)),
        unknown("resolve", "sampleRates")
    );
    assert_eq!(
        error_text(&reexpress_doc(
            r#"{"frame":"0"}"#,
            "44100",
            r#","divisions":[5]"#
        )),
        unknown("reexpress", "divisions")
    );
    assert_eq!(
        error_text(&reexpress_doc(
            r#"{"frame":"0"}"#,
            "44100",
            r#","barCount":1"#
        )),
        unknown("reexpress", "barCount")
    );
    let grid = format!(r#"{{"version":"0.2",{TIMELINE},{GRID_TAIL},"points":[]}}"#);
    assert_eq!(error_text(&grid), unknown("grid", "points"));
    let grid = format!(r#"{{"version":"0.2",{TIMELINE},{GRID_TAIL},"sampleRates":[44100]}}"#);
    assert_eq!(error_text(&grid), unknown("grid", "sampleRates"));
    // `operation` itself is defined.
    assert!(decode_any_request(grid_doc("0.2", r#","operation":"grid""#).as_bytes()).is_ok());
}

#[test]
fn unknown_fields_are_found_at_any_depth_of_a_point_with_their_own_path() {
    let unknown = |operation: &str, path: &str| {
        format!(
            r#"{{"kind":"error","version":"0.2","code":"invalid-field","field":"{path}","rule":"unknown-field","message":"The request has a field the {operation} operation does not define: {path}."}}"#
        )
    };
    let point = |extra: &str| {
        format!(r#"{{"bar":1,"span":1{extra},"fraction":{{"numerator":"0","denominator":"1"}}}}"#)
    };
    assert_eq!(
        error_text(&resolve_doc(&point(r#","start":1"#), "")),
        unknown("resolve", "points[0].start")
    );
    let fraction_extra =
        r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1","exact":true}}"#;
    assert_eq!(
        error_text(&resolve_doc(fraction_extra, "")),
        unknown("resolve", "points[0].fraction.exact")
    );
    let coordinate = |inner: &str| format!(r#"{{"coordinate":{inner}}}"#);
    assert_eq!(
        error_text(&reexpress_doc(
            &coordinate(
                r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1","x":1}}"#
            ),
            "44100",
            ""
        )),
        unknown("reexpress", "points[0].coordinate.fraction.x")
    );
    assert_eq!(
        error_text(&reexpress_doc(
            &coordinate(
                r#"{"bar":1,"span":1,"x":1,"fraction":{"numerator":"0","denominator":"1"}}"#
            ),
            "44100",
            ""
        )),
        unknown("reexpress", "points[0].coordinate.x")
    );
    assert_eq!(
        error_text(&reexpress_doc(
            r#"{"frame":"1","remainder":{"numerator":"1","denominator":"2","x":1}}"#,
            "44100",
            ""
        )),
        unknown("reexpress", "points[0].remainder.x")
    );
    assert_eq!(
        error_text(&reexpress_doc(r#"{"frame":"1","x":1}"#, "44100", "")),
        unknown("reexpress", "points[0].x")
    );
}

#[test]
fn unknown_fields_are_found_in_the_documented_order() {
    let field = |text: &str| error_of(text).field.clone().expect("a field");
    // Root before tempo before meter before points.
    let text = r#"{"version":"0.2","operation":"resolve","tempo":{"value":"120","note":"quarter","t":1},"meter":{"numerator":4,"denominator":4,"m":1},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{"bar":1,"span":1,"p":1,"fraction":{"numerator":"0","denominator":"1"}}],"root":1}"#;
    assert_eq!(field(text), "root");
    assert_eq!(field(&text.replace(r#","root":1"#, "")), "tempo.t");
    assert_eq!(
        field(&text.replace(r#","root":1"#, "").replace(r#","t":1"#, "")),
        "meter.m"
    );
    assert_eq!(
        field(
            &text
                .replace(r#","root":1"#, "")
                .replace(r#","t":1"#, "")
                .replace(r#","m":1"#, "")
        ),
        "points[0].p"
    );
    // Within the points: an entry, then its nested objects, then the next entry.
    let first = r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1","f":1}}"#;
    let second = r#"{"bar":1,"span":1,"s":1,"fraction":{"numerator":"0","denominator":"1"}}"#;
    assert_eq!(
        field(&resolve_doc(&format!("{first},{second}"), "")),
        "points[0].fraction.f"
    );
    assert_eq!(
        field(&resolve_doc(&format!("{second},{first}"), "")),
        "points[0].s"
    );
    // Reexpress: the coordinate, its fraction, then the remainder.
    let coordinate_then_remainder = r#"{"frame":"1","remainder":{"numerator":"1","denominator":"2","r":1}},{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1","f":1}}}"#;
    assert_eq!(
        field(&reexpress_doc(coordinate_then_remainder, "44100", "")),
        "points[0].remainder.r"
    );
    // Unknown fields (step 4) come before every shape fault (step 5), even in an earlier point.
    let text = resolve_doc(
        &format!(
            "{},{}",
            coord("1", "1", r#""01""#, r#""2""#),
            r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"},"late":1}"#
        ),
        "",
    );
    assert_eq!(field(&text), "points[1].late");
}

// ---------------------------------------------------------------------------
// Step 5 order (D5, decoder level) and what the decoder does not judge
// ---------------------------------------------------------------------------

#[test]
fn shape_faults_are_found_in_the_fixed_order_and_the_lowest_index_wins() {
    let field = |text: &str| error_of(text).field.clone().expect("a field");
    // The timeline's fields come before the operation's.
    let text = format!(
        r#"{{"version":"0.2","operation":"resolve","tempo":{{"value":"120","note":5}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{}]}}"#,
        coord("1", "1", r#""01""#, r#""2""#)
    );
    assert_eq!(field(&text), "tempo.note");
    // sampleRate comes before the points.
    let text = resolve_doc(&coord("1", "1", r#""01""#, r#""2""#), "")
        .replace(r#""sampleRate":48000"#, r#""sampleRate":"x""#);
    assert_eq!(field(&text), "sampleRate");
    // The lowest index of the shape faults wins.
    let bad = coord("1", "1", r#""01""#, r#""2""#);
    let good = origin();
    assert_eq!(
        field(&resolve_doc(&format!("{good},{bad},{bad}"), "")),
        "points[1].fraction.numerator"
    );
    // Within one point the parts come in order: bar, span, numerator, denominator.
    let point = r#"{"bar":1.5,"span":"x","fraction":{"numerator":"01","denominator":"-1"}}"#;
    assert_eq!(field(&resolve_doc(point, "")), "points[0].bar");
    let point = r#"{"bar":1,"span":"x","fraction":{"numerator":"01","denominator":"-1"}}"#;
    assert_eq!(field(&resolve_doc(point, "")), "points[0].span");
    let point = r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"-1"}}"#;
    assert_eq!(
        field(&resolve_doc(point, "")),
        "points[0].fraction.denominator"
    );
    // Reexpress: the points come before the sample rates, which come before frameRounding.
    let text = reexpress_doc(
        r#"{"frame":"0"},{"frame":"01"}"#,
        r#""x""#,
        r#","frameRounding":1"#,
    );
    assert_eq!(field(&text), "points[1].frame");
    let text = reexpress_doc(r#"{"frame":"0"}"#, r#""x""#, r#","frameRounding":1"#);
    assert_eq!(field(&text), "sampleRates[0]");
    let text = reexpress_doc(r#"{"frame":"0"}"#, "44100", r#","frameRounding":1"#);
    assert_eq!(field(&text), "frameRounding");
    // In resolve the divisions come before frameRounding.
    let text = resolve_doc(&good, r#","divisions":["x"],"frameRounding":1"#);
    assert_eq!(field(&text), "divisions[0]");
    let text = resolve_doc(&good, r#","divisions":[5],"frameRounding":1"#);
    assert_eq!(field(&text), "frameRounding");
}

#[test]
fn the_decoder_keeps_counts_ranges_zero_denominators_and_huge_components_for_step_6() {
    // 10,001 points decode: the count is judged by the engine.
    let points = vec![origin(); limits::POINTS_PER_REQUEST + 1].join(",");
    assert_eq!(resolve_of(&resolve_doc(&points, "")).points.len(), 10_001);
    // Nine sample rates, and none, decode.
    let rates = reexpress_of(&reexpress_doc(r#"{"frame":"0"}"#, "1,2,3,4,5,6,7,8,9", ""));
    assert_eq!(rates.sample_rates.len(), 9);
    assert!(
        reexpress_of(&reexpress_doc(r#"{"frame":"0"}"#, "", ""))
            .sample_rates
            .is_empty()
    );
    // A zero denominator, a fraction of 1 or more, a span or bar out of range, a
    // component of 40 digits and a sample rate above its limit all decode.
    let odd = [
        coord("1", "1", r#""0""#, r#""0""#),
        coord("1", "1", r#""1""#, r#""1""#),
        coord("1", "99", r#""0""#, r#""1""#),
        coord("0", "1", r#""0""#, r#""1""#),
        coord("1010001", "1", r#""0""#, r#""1""#),
        coord("99999999999999999999", "1", r#""0""#, r#""1""#),
        coord(
            "1",
            "1",
            &format!("\"{ABOVE_BOUND}\""),
            &format!("\"{ABOVE_BOUND}\""),
        ),
        coord("-1", "1", r#""0""#, r#""1""#),
    ]
    .join(",");
    let request = resolve_of(&resolve_doc(&odd, ""));
    assert_eq!(request.points.len(), 8);
    assert!(
        request
            .points
            .get(6)
            .is_some_and(|point| point.fraction.numerator.exceeds_bound())
    );
    assert_eq!(
        request
            .points
            .first()
            .map(|p| p.fraction.denominator.as_str()),
        Some("0")
    );
    let request = reexpress_of(&reexpress_doc(
        &format!(
            r#"{{"frame":"{ABOVE_BOUND}","remainder":{{"numerator":"3","denominator":"2"}}}}"#
        ),
        "1000001,0",
        "",
    ));
    assert_eq!(request.sample_rates, vec![whole(1_000_001), whole(0)]);
    // The values of the timeline are not judged here either.
    let text = resolve_doc("", "").replace(r#""value":"120""#, r#""value":"abc""#);
    assert_eq!(resolve_of(&text).tempo.value, "abc");
}

// ---------------------------------------------------------------------------
// D2: the version an error carries
// ---------------------------------------------------------------------------

#[test]
fn an_error_found_after_the_version_is_identified_carries_that_version() {
    let at_0_2 = [
        // step 3b
        grid_doc("0.2", r#","operation":2"#),
        // step 4
        grid_doc("0.2", r#","bogus":1"#),
        // step 5, in each operation
        grid_doc("0.2", "").replace(r#""sampleRate":48000"#, r#""sampleRate":"x""#),
        grid_doc("0.2", "").replace(r#""startBar":1,"#, ""),
        resolve_doc("1", ""),
        resolve_doc(&coord("1", "1", r#""01""#, r#""1""#), ""),
        reexpress_doc("{}", "44100", ""),
    ];
    for text in &at_0_2 {
        let error = error_of(text);
        assert_eq!(error.version, "0.2", "{text}");
        assert!(error.requested_version.is_none(), "{text}");
        assert!(encode_error(&error).starts_with(r#"{"kind":"error","version":"0.2","#));
        // The grid-only entry agrees for the requests it reads.
        if !text.contains("resolve") && !text.contains("reexpress") {
            assert_eq!(
                decode_request(text.as_bytes()).unwrap_err(),
                error,
                "{text}"
            );
        }
    }
    // A 0.1 request keeps 0.1 for every error.
    for text in [
        grid_doc("0.1", r#","bogus":1"#),
        grid_doc("0.1", "").replace(r#""sampleRate":48000"#, r#""sampleRate":"x""#),
    ] {
        assert_eq!(error_of(&text).version, "0.1");
    }
}

#[test]
fn an_error_found_before_the_version_is_identified_carries_0_1() {
    let mut oversized = br#"{"version":"0.2"}"#.to_vec();
    oversized.resize(limits::REQUEST_BYTES + 1, b' ');
    let deep = format!(
        r#"{{"version":"0.2","a":{}{}}}"#,
        "[".repeat(70),
        "]".repeat(70)
    );
    let before: Vec<(&str, Vec<u8>)> = vec![
        ("request-bytes", oversized),
        ("empty", Vec::new()),
        (
            "not-utf-8",
            b"{\"version\":\"0.2\",\"x\":\"\xff\"}".to_vec(),
        ),
        ("not-json", br#"{"version":"#.to_vec()),
        ("nesting", deep.into_bytes()),
        (
            "duplicate",
            br#"{"version":"0.2","operation":"resolve","operation":"resolve"}"#.to_vec(),
        ),
        ("not-an-object", b"[]".to_vec()),
        ("no version", br#"{"operation":"resolve"}"#.to_vec()),
        (
            "version type",
            br#"{"version":0.2,"operation":"resolve"}"#.to_vec(),
        ),
        (
            "version format",
            br#"{"version":"v2","operation":"resolve"}"#.to_vec(),
        ),
        (
            "unsupported",
            br#"{"version":"99.0","operation":"resolve"}"#.to_vec(),
        ),
        (
            "unsupported, 0.9",
            br#"{"version":"0.9","operation":"resolve"}"#.to_vec(),
        ),
    ];
    for (name, input) in before {
        let error = decode_any_request(&input).expect_err(name);
        assert_eq!(error.version, "0.1", "{name}");
    }
    // The encoder's fallback text and the constructors with no request stay 0.1.
    assert_eq!(ContractError::engine_failure().version, "0.1");
    assert_eq!(ContractError::unexpected_argument().version, "0.1");
    assert_eq!(ContractError::wasm_start_failure().version, "0.1");
    // The error lists all eight supported versions, comma and space joined.
    let error = decode_any_request(br#"{"version":"99.0"}"#).unwrap_err();
    assert_eq!(
        encode_error(&error),
        r#"{"kind":"error","version":"0.1","requestedVersion":"99.0","code":"unsupported-version","message":"Contract version 99.0 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
    );
}

#[test]
fn at_version_changes_the_envelope_version_and_nothing_else() {
    let zero_two = ContractVersion::parse("0.2").expect("0.2");
    let error = ContractError::unknown_field("bogus");
    let moved = error.clone().at_version(&zero_two);
    assert_eq!(moved.version, "0.2");
    assert_eq!(
        encode_error(&moved),
        encode_error(&error).replacen(r#""version":"0.1""#, r#""version":"0.2""#, 1)
    );
    assert_eq!(moved.clone().at_version(&ContractVersion::current()), error);
}

// ---------------------------------------------------------------------------
// The new constructors and their wording
// ---------------------------------------------------------------------------

#[test]
fn the_constructors_for_the_value_checks_carry_the_documented_wording() {
    let cases: Vec<(ContractError, &str)> = vec![
        (
            ContractError::points_per_request(),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"points","limit":{"name":"points-per-request","value":"10000"},"message":"The request lists more than 10000 points."}"#,
        ),
        (
            ContractError::sample_rates_per_request(),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"sampleRates","limit":{"name":"sample-rates-per-request","value":"8"},"message":"The request lists more than 8 sample rates."}"#,
        ),
        (
            ContractError::bar_number_limit("points[0].bar"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"points[0].bar","limit":{"name":"bar-number","value":"1010000"},"message":"Points[0] bar is above the limit of 1010000."}"#,
        ),
        (
            ContractError::sample_rate_limit_at("sampleRates[3]"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"sampleRates[3]","limit":{"name":"sample-rate","value":"1000000"},"message":"Sample rates[3] is above the limit of 1000000."}"#,
        ),
        (
            ContractError::empty_sample_rates(),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"sampleRates","rule":"allowed-range","message":"Sample rates must list at least one rate."}"#,
        ),
        (
            ContractError::span_range("points[2].span", 4),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"points[2].span","rule":"allowed-range","message":"Points[2] span must be from 1 to 4."}"#,
        ),
        (
            ContractError::fraction_range("points[0].fraction"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"points[0].fraction","rule":"allowed-range","message":"Points[0] fraction must be at least 0 and less than 1."}"#,
        ),
        (
            ContractError::fraction_range("points[1].remainder"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"points[1].remainder","rule":"allowed-range","message":"Points[1] remainder must be at least 0 and less than 1."}"#,
        ),
        (
            ContractError::denominator_positive("points[0].fraction.denominator"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"points[0].fraction.denominator","rule":"positive-whole-number","message":"Points[0] fraction denominator must be a whole number of 1 or more."}"#,
        ),
        (
            ContractError::positive_whole_number("points[4].span"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"points[4].span","rule":"positive-whole-number","message":"Points[4] span must be a whole number of 1 or more."}"#,
        ),
        (
            ContractError::positive_whole_number("sampleRates[0]"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"sampleRates[0]","rule":"positive-whole-number","message":"Sample rates[0] must be a whole number of 1 or more."}"#,
        ),
        (
            ContractError::unrepresentable_at("points[1]"),
            r#"{"kind":"error","version":"0.1","code":"unrepresentable-value","field":"points[1]","rule":"exact-value-bound","limit":{"name":"exact-integer-magnitude","value":"170141183460469231731687303715884105727"},"message":"A required exact value is too large to represent."}"#,
        ),
        (
            ContractError::decimal_text("points[0].fraction.numerator"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"points[0].fraction.numerator","rule":"decimal-text","message":"Points[0] fraction numerator must be written as digits with no sign and no leading zeros, such as 3 or 0."}"#,
        ),
        (
            ContractError::item_form("points[7]"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"points[7]","rule":"item-form","message":"Points[7] must have exactly one of coordinate and frame."}"#,
        ),
        (
            ContractError::operation_allowed_value(),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve or reexpress."}"#,
        ),
        (
            ContractError::unknown_field_for(Operation::Resolve, "startBar"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"startBar","rule":"unknown-field","message":"The request has a field the resolve operation does not define: startBar."}"#,
        ),
        (
            ContractError::unknown_field_for(Operation::Reexpress, "points[0].coordinate.x"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"points[0].coordinate.x","rule":"unknown-field","message":"The request has a field the reexpress operation does not define: points[0].coordinate.x."}"#,
        ),
        (
            ContractError::unknown_field_for(Operation::Grid, "bogus"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"bogus","rule":"unknown-field","message":"The request has a field this version does not define: bogus."}"#,
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(encode_error(&error), expected);
    }
    assert_eq!(limits::POINTS_PER_REQUEST, 10_000);
    assert_eq!(limits::BAR_NUMBER, 1_010_000);
    assert_eq!(limits::SAMPLE_RATES_PER_REQUEST, 8);
}

// ---------------------------------------------------------------------------
// The raw cases the decoder answers (the rest are the engine's value checks)
// ---------------------------------------------------------------------------

/// The new and changed raw cases the shared decoder itself answers.
const DECODER_CASES: [&str; 8] = [
    "operation-in-0-1-request",
    "operation-not-in-0-2",
    "operation-wrong-type",
    "duplicate-key-before-version",
    "resolve-numerator-leading-zero",
    "resolve-shape-before-value",
    "resolve-unknown-field-start-bar",
    "reexpress-both-forms",
];

/// The new raw cases that pass the decoder and are refused at steps 6 and 7.
const ENGINE_CASES: [&str; 11] = [
    "grid-0-2-error-carries-0-2",
    "resolve-fraction-not-below-one",
    "resolve-output-beyond-bound",
    "resolve-input-component-above-bound",
    "resolve-denominator-zero",
    "resolve-span-out-of-range",
    "resolve-bar-over-limit",
    "resolve-first-failing-point",
    "reexpress-too-many-rates",
    "reexpress-no-rates",
    "reexpress-rate-over-limit",
];

fn raw_case(name: &str) -> timetravel_contract::fixtures::RawInputCase {
    let path = format!("{FIXTURES}/raw/{name}.json");
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    parse_raw_input_case(&text).unwrap_or_else(|error| panic!("{path}: {error:?}"))
}

#[test]
fn the_decoder_returns_exactly_the_recorded_error_of_each_decoder_level_raw_case() {
    for name in DECODER_CASES {
        let case = raw_case(name);
        let error = decode_any_request(&case.input.to_bytes()).expect_err(name);
        assert_eq!(error, case.expected, "{name}");
        assert_eq!(encode_error(&error), encode_error(&case.expected), "{name}");
    }
    // The changed case: its supported list is read from the supported set.
    let case = raw_case("version-99-0");
    assert_eq!(
        decode_any_request(&case.input.to_bytes()),
        Err(case.expected.clone())
    );
    assert_eq!(decode_request(&case.input.to_bytes()), Err(case.expected));
}

#[test]
fn the_engine_level_raw_cases_pass_the_decoder_so_that_steps_6_and_7_see_them() {
    for name in ENGINE_CASES {
        let case = raw_case(name);
        let decoded = decode_any_request(&case.input.to_bytes());
        assert!(
            decoded.is_ok(),
            "{name} is a value fault, not a shape fault: {decoded:?}"
        );
    }
    // The twenty cases are the nineteen new ones and the changed one, less
    // `version-99-0`, which the previous test covers.
    assert_eq!(DECODER_CASES.len() + ENGINE_CASES.len(), 19);
}

// ---------------------------------------------------------------------------
// Results
// ---------------------------------------------------------------------------

fn load_example(folder: &str, name: &str) -> OperationExample {
    let path = format!("{FIXTURES}/{folder}/{name}.json");
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    parse_operation_example(&text).unwrap_or_else(|error| panic!("{path}: {error:?}"))
}

fn example_files() -> Vec<(String, String)> {
    let mut files = Vec::new();
    for folder in ["envelope", "resolve", "reexpress"] {
        let mut names: Vec<String> = fs::read_dir(format!("{FIXTURES}/{folder}"))
            .unwrap_or_else(|error| panic!("{folder}: {error}"))
            .map(|entry| entry.expect("an entry").path())
            .filter_map(|path| {
                (path.extension()? == "json")
                    .then(|| path.file_stem()?.to_str().map(str::to_owned))?
            })
            .collect();
        names.sort();
        files.extend(names.into_iter().map(|name| (folder.to_owned(), name)));
    }
    files
}

#[test]
fn encode_answer_of_a_grid_result_equals_encode_result_byte_for_byte() {
    for name in ["grid-0-2-default-operation", "grid-0-2-explicit-operation"] {
        let example = load_example("envelope", name);
        let AnswerOutcome::Answer(Answer::Grid(result)) = example.expected else {
            panic!("{name}: a grid result");
        };
        assert_eq!(result.version, "0.2");
        assert_eq!(
            encode_answer(&Answer::Grid(result.clone())),
            encode_result(&result),
            "{name}"
        );
        assert_eq!(
            encode_answer(&Answer::from(result.clone())),
            encode_result(&result),
            "{name} through From"
        );
        assert_eq!(
            encode_answer_outcome(&Ok(Answer::Grid(result.clone()))),
            encode_result(&result)
        );
    }
}

#[test]
fn every_operation_example_round_trips_through_the_answer_encoder_and_decoder() {
    let files = example_files();
    assert_eq!(
        files.len(),
        14,
        "2 envelope, 8 resolve, 4 reexpress: {files:?}"
    );
    for (folder, name) in files {
        let path = format!("{FIXTURES}/{folder}/{name}.json");
        let text = fs::read_to_string(&path).expect("a fixture");
        let example =
            parse_operation_example(&text).unwrap_or_else(|error| panic!("{path}: {error:?}"));
        assert_eq!(example.name, name);
        let AnswerOutcome::Answer(answer) = example.expected else {
            panic!("{name}: a result");
        };
        // The recorded document, compared as a value (the file is indented).
        let recorded: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        let written = encode_answer(&answer);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&written).expect("JSON"),
            recorded["expected"],
            "{name}"
        );
        // And back: the encoded text reads as the same answer, compactly.
        assert_eq!(
            decode_answer(&written),
            Ok(AnswerOutcome::Answer(answer.clone())),
            "{name}"
        );
        assert!(!written.contains(['\n', ' ']), "{name}: compact");
        // The kind tells the operation.
        let kind = match (&answer, folder.as_str()) {
            (Answer::Grid(_), "envelope") => "grid-result",
            (Answer::Resolve(_), "resolve") => "resolve-result",
            (Answer::Reexpress(_), "reexpress") => "reexpress-result",
            other => panic!("{name}: the result {other:?} is in the wrong folder"),
        };
        assert!(
            written.starts_with(&format!(r#"{{"kind":"{kind}","version":"0.2","#)),
            "{name}"
        );
        // The request kept as it would be sent decodes to the matching operation.
        let request = decode_any_request(example.request.as_bytes())
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let operation_matches = matches!(
            (&request, &answer),
            (AnyRequest::Grid(_), Answer::Grid(_))
                | (AnyRequest::Resolve(_), Answer::Resolve(_))
                | (AnyRequest::Reexpress(_), Answer::Reexpress(_))
        );
        assert!(operation_matches, "{name}");
        assert_eq!(request.version().as_str(), "0.2");
    }
}

fn position(bar: i64, frame: &str, divisions: Vec<u64>) -> Position {
    let zero = Fraction {
        numerator: "0".to_owned(),
        denominator: "1".to_owned(),
    };
    Position {
        coordinate: timetravel_contract::MusicalCoordinate {
            bar,
            span: 1,
            fraction: zero.clone(),
        },
        time: FramePosition {
            frame: frame.to_owned(),
            remainder: zero.clone(),
        },
        elapsed_seconds: zero,
        frames: vec![frame.to_owned()],
        nearest_frame: None,
        divisions,
    }
}

#[test]
fn a_resolve_result_keeps_request_order_and_repeats_and_always_has_divisions() {
    let result = ResolveResult {
        version: "0.2".to_owned(),
        points: vec![
            position(2, "96000", vec![]),
            position(1, "0", vec![5]),
            position(2, "96000", vec![]),
        ],
        unavailable_spans: vec![UnavailableSpan {
            division: 24_001,
            span: 1,
            first_bar: None,
            last_bar: None,
            reason: "step-shorter-than-one-frame".to_owned(),
            frames_per_step: Fraction {
                numerator: "24000".to_owned(),
                denominator: "24001".to_owned(),
            },
        }],
    };
    let text = encode_answer(&Answer::from(result.clone()));
    assert!(text.starts_with(
        r#"{"kind":"resolve-result","version":"0.2","points":[{"coordinate":{"bar":2,"#
    ));
    assert!(
        text.contains(r#""divisions":[]"#),
        "an empty divisions list is written"
    );
    assert!(text.ends_with(r#""unavailableSpans":[{"division":24001,"span":1,"reason":"step-shorter-than-one-frame","framesPerStep":{"numerator":"24000","denominator":"24001"}}]}"#));
    assert_eq!(
        decode_answer(&text),
        Ok(AnswerOutcome::Answer(Answer::Resolve(result.clone())))
    );
    // Order and repeats survive the round trip.
    let Ok(AnswerOutcome::Answer(Answer::Resolve(back))) = decode_answer(&text) else {
        panic!("a resolve result");
    };
    assert_eq!(back.points, result.points);
    // No points is a valid result.
    let empty = ResolveResult {
        version: "0.2".to_owned(),
        points: Vec::new(),
        unavailable_spans: Vec::new(),
    };
    assert_eq!(
        encode_answer(&Answer::Resolve(empty)),
        r#"{"kind":"resolve-result","version":"0.2","points":[],"unavailableSpans":[]}"#
    );
}

#[test]
fn a_reexpress_result_keeps_the_rates_in_request_order_with_repeats_and_nearest_frame_when_set() {
    let zero = Fraction {
        numerator: "0".to_owned(),
        denominator: "1".to_owned(),
    };
    let entry = |rate: u64, frame: &str, nearest: Option<&str>| RateEntry {
        sample_rate: rate,
        time: FramePosition {
            frame: frame.to_owned(),
            remainder: zero.clone(),
        },
        frames: vec![frame.to_owned()],
        nearest_frame: nearest.map(str::to_owned),
    };
    let result = ReexpressResult {
        version: "0.2".to_owned(),
        points: vec![ReexpressedPoint {
            elapsed_seconds: Fraction {
                numerator: "1".to_owned(),
                denominator: "2".to_owned(),
            },
            at_rates: vec![
                entry(96_000, "48000", Some("48000")),
                entry(44_100, "22050", Some("22050")),
                entry(96_000, "48000", Some("48000")),
            ],
        }],
    };
    let text = encode_answer(&Answer::Reexpress(result.clone()));
    assert_eq!(
        text,
        r#"{"kind":"reexpress-result","version":"0.2","points":[{"elapsedSeconds":{"numerator":"1","denominator":"2"},"atRates":[{"sampleRate":96000,"time":{"frame":"48000","remainder":{"numerator":"0","denominator":"1"}},"frames":["48000"],"nearestFrame":"48000"},{"sampleRate":44100,"time":{"frame":"22050","remainder":{"numerator":"0","denominator":"1"}},"frames":["22050"],"nearestFrame":"22050"},{"sampleRate":96000,"time":{"frame":"48000","remainder":{"numerator":"0","denominator":"1"}},"frames":["48000"],"nearestFrame":"48000"}]}]}"#
    );
    assert_eq!(
        decode_answer(&text),
        Ok(AnswerOutcome::Answer(Answer::Reexpress(result)))
    );
    // Without rounding the field is absent.
    let without = entry(44_100, "22050", None);
    let result = ReexpressResult {
        version: "0.2".to_owned(),
        points: vec![ReexpressedPoint {
            elapsed_seconds: zero.clone(),
            at_rates: vec![without],
        }],
    };
    assert!(!encode_answer(&Answer::Reexpress(result)).contains("nearestFrame"));
}

#[test]
fn encode_answer_outcome_writes_an_error_as_encode_error_does_and_decode_answer_reads_all_kinds() {
    let error = ContractError::points_per_request()
        .at_version(&ContractVersion::parse("0.2").expect("0.2"));
    assert_eq!(
        encode_answer_outcome(&Err(error.clone())),
        encode_error(&error)
    );
    assert_eq!(
        decode_answer(&encode_error(&error)),
        Ok(AnswerOutcome::Error(error))
    );
    // Unknown result fields are ignored, as a caller must (BR1.4).
    let open = r#"{"kind":"resolve-result","version":"0.2","points":[],"unavailableSpans":[],"addedLater":true}"#;
    assert!(matches!(
        decode_answer(open),
        Ok(AnswerOutcome::Answer(Answer::Resolve(_)))
    ));
    // Not an outcome: a different kind, no kind, or not JSON.
    assert!(decode_answer(r#"{"kind":"locate-result","version":"0.3"}"#).is_err());
    assert!(decode_answer(r#"{"version":"0.2","points":[]}"#).is_err());
    assert!(decode_answer("not JSON").is_err());
    // A grid result still reads through the old decoder as well.
    let example = load_example("envelope", "grid-0-2-default-operation");
    let AnswerOutcome::Answer(Answer::Grid(result)) = example.expected else {
        panic!("a grid result");
    };
    assert!(matches!(
        timetravel_contract::decode_outcome(&encode_result(&result)),
        Ok(timetravel_contract::Outcome::GridResult(_))
    ));
}
