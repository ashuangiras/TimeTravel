//! Tests for contract 0.3 at the contract layer: the version gate on the
//! operation (step 3b), the `locate` and `offset` request shapes, the order of
//! the decoder's checks, the version an error carries (D2), the two new result
//! kinds, the new error wording and the raw cases of the new rules. Written
//! before the behaviour.
//!
//! The decoder checks steps 1 to 5 only. The counts of `times` and `items`, the
//! unit, a remainder below 1, a zero denominator and a component above
//! 2^127 - 1 are step 6 value checks that `EngineApi` owns, so these tests show
//! that the decoder KEEPS such values and does not refuse them.

use std::fs;

use timetravel_contract::fixtures::{RawInputCase, parse_raw_input_case};
use timetravel_contract::{
    Answer, AnswerOutcome, AnyRequest, ContractError, ContractVersion, DurationUnit, ErrorCode,
    ExactText, Fraction, FractionInput, FramePosition, LATEST_VERSION, LocateRequest, LocateResult,
    LocatedTime, MusicalCoordinate, OffsetRequest, OffsetResult, Operation, Position,
    SUPPORTED_VERSIONS, SignedExactText, SignedFraction, SignedFractionInput, TimeInput,
    UnavailableSpan, WholeNumber, decode_answer, decode_any_request, decode_request, encode_answer,
    encode_answer_outcome, encode_error, limits,
};

const TIMELINE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
const BOUND: &str = "170141183460469231731687303715884105727";
const ABOVE_BOUND: &str = "170141183460469231731687303715884105728";
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures");

const FIVE_NAMES: &str = "Operation must be one of grid, resolve, reexpress, locate or offset.";
const THREE_NAMES: &str = "Operation must be one of grid, resolve or reexpress.";

fn frame(text: &str) -> String {
    format!(r#"{{"frame":"{text}"}}"#)
}

fn fraction(numerator: &str, denominator: &str) -> String {
    format!(r#"{{"numerator":"{numerator}","denominator":"{denominator}"}}"#)
}

fn origin() -> String {
    format!(r#"{{"bar":1,"span":1,"fraction":{}}}"#, fraction("0", "1"))
}

fn by(numerator: &str, denominator: &str, unit: &str) -> String {
    format!(
        r#"{{"amount":{},"unit":"{unit}"}}"#,
        fraction(numerator, denominator)
    )
}

/// One offset item: the origin moved by `by`.
fn item(by: &str) -> String {
    format!(r#"{{"from":{},"by":{by}}}"#, origin())
}

fn locate_doc(times: &str, extra: &str) -> String {
    format!(r#"{{"version":"0.3","operation":"locate",{TIMELINE},"times":[{times}]{extra}}}"#)
}

fn offset_doc(items: &str, extra: &str) -> String {
    format!(r#"{{"version":"0.3","operation":"offset",{TIMELINE},"items":[{items}]{extra}}}"#)
}

fn grid_doc(version: &str, operation: &str) -> String {
    format!(
        r#"{{"version":"{version}"{operation},{TIMELINE},"startBar":1,"barCount":1,"divisions":[5,6]}}"#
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

fn field_of(text: &str) -> String {
    error_of(text).field.clone().expect("an error with a field")
}

fn locate_of(text: &str) -> LocateRequest {
    match decode_any_request(text.as_bytes()) {
        Ok(AnyRequest::Locate(request)) => request,
        other => panic!("expected a locate request, got {other:?}"),
    }
}

fn offset_of(text: &str) -> OffsetRequest {
    match decode_any_request(text.as_bytes()) {
        Ok(AnyRequest::Offset(request)) => request,
        other => panic!("expected an offset request, got {other:?}"),
    }
}

fn exact(text: &str) -> ExactText {
    ExactText::parse(text).expect("canonical decimal text")
}

fn signed_exact(text: &str) -> SignedExactText {
    SignedExactText::parse(text).expect("canonical signed decimal text")
}

fn signed_fraction_input(numerator: &str, denominator: &str) -> SignedFractionInput {
    SignedFractionInput {
        numerator: signed_exact(numerator),
        denominator: exact(denominator),
    }
}

fn fraction_input(numerator: &str, denominator: &str) -> FractionInput {
    FractionInput {
        numerator: exact(numerator),
        denominator: exact(denominator),
    }
}

/// The error document of an `invalid-field` fault of a 0.3 request.
fn invalid_field(field: &str, rule: &str, message: &str) -> String {
    format!(
        r#"{{"kind":"error","version":"0.3","code":"invalid-field","field":"{field}","rule":"{rule}","message":"{message}"}}"#
    )
}

// ---------------------------------------------------------------------------
// The version gate on the operation (step 3b, D-5)
// ---------------------------------------------------------------------------

#[test]
fn the_supported_set_is_0_1_to_0_8_and_0_1_stays_the_error_version() {
    assert_eq!(
        SUPPORTED_VERSIONS.as_slice(),
        ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]
    );
    assert_eq!(LATEST_VERSION, "0.8");
    assert_eq!(timetravel_contract::CURRENT_VERSION, "0.1");
    assert_eq!(ContractVersion::latest().as_str(), "0.8");
    assert_eq!(ContractVersion::current().as_str(), "0.1");
    for supported in ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"] {
        assert!(
            ContractVersion::parse(supported).is_some_and(|version| version.is_supported()),
            "{supported}"
        );
    }
    for unsupported in ["0.9", "0.03", "0.30", "1.0", "99.0"] {
        assert!(
            ContractVersion::parse(unsupported).is_some_and(|version| !version.is_supported()),
            "{unsupported}"
        );
    }
}

#[test]
fn each_version_defines_its_own_set_of_operations() {
    let names = |version: &str| -> Vec<&'static str> {
        ContractVersion::parse(version)
            .expect("a version")
            .operations()
            .iter()
            .map(|operation| operation.as_str())
            .collect()
    };
    assert_eq!(names("0.1"), ["grid"]);
    assert_eq!(names("0.2"), ["grid", "resolve", "reexpress"]);
    // 0.3 keeps its own five names: the five 0.4 operations do not exist in it.
    assert_eq!(
        names("0.3"),
        ["grid", "resolve", "reexpress", "locate", "offset"]
    );
    assert_eq!(
        names("0.4"),
        [
            "grid",
            "resolve",
            "reexpress",
            "locate",
            "offset",
            "phase",
            "unphase",
            "coincidence",
            "window",
            "count"
        ]
    );
    assert!(
        names("0.9").is_empty(),
        "an unsupported version defines none"
    );
    // The ten names are read and written back, exactly.
    assert_eq!(Operation::ALL.len(), 10);
    for operation in Operation::ALL {
        assert_eq!(Operation::from_name(operation.as_str()), Some(operation));
    }
    assert_eq!(Operation::from_name("locate"), Some(Operation::Locate));
    assert_eq!(Operation::from_name("offset"), Some(Operation::Offset));
    for bad in ["Locate", "offset ", " locate", "", "Phase", "ramp"] {
        assert_eq!(Operation::from_name(bad), None, "{bad:?}");
    }
}

#[test]
fn a_0_3_request_names_each_of_the_five_operations() {
    let reexpress = format!(
        r#"{{"version":"0.3","operation":"reexpress",{TIMELINE},"points":[{}],"sampleRates":[44100]}}"#,
        frame("0")
    );
    let resolve = format!(
        r#"{{"version":"0.3","operation":"resolve",{TIMELINE},"points":[{}]}}"#,
        origin()
    );
    let documents = [
        (grid_doc("0.3", ""), Operation::Grid),
        (grid_doc("0.3", r#","operation":"grid""#), Operation::Grid),
        (resolve, Operation::Resolve),
        (reexpress, Operation::Reexpress),
        (locate_doc(&frame("0"), ""), Operation::Locate),
        (
            offset_doc(&item(&by("1", "2", "bars")), ""),
            Operation::Offset,
        ),
    ];
    for (text, operation) in documents {
        let request =
            decode_any_request(text.as_bytes()).unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(request.operation(), operation, "{text}");
        assert_eq!(request.version().as_str(), "0.3", "{text}");
    }
    // The grid-only entry still reads a 0.3 grid request.
    assert!(decode_request(grid_doc("0.3", "").as_bytes()).is_ok());
}

#[test]
fn a_0_3_request_naming_any_other_operation_is_allowed_value_with_the_five_name_message() {
    let expected = invalid_field("operation", "allowed-value", FIVE_NAMES);
    for value in [
        "phase",
        "window",
        "count",
        "coincidence",
        "Locate",
        "offset ",
        "",
    ] {
        // Step 3b comes before the unknown-field check, wherever `operation` sits
        // in the document, and before any shape check.
        let documents = [
            grid_doc("0.3", &format!(r#","operation":"{value}""#)),
            format!(r#"{{"version":"0.3",{TIMELINE},"operation":"{value}"}}"#),
            format!(r#"{{"version":"0.3","operation":"{value}","bogus":1,{TIMELINE}}}"#),
            format!(
                r#"{{"version":"0.3","operation":"{value}","times":[],"items":[],{TIMELINE}}}"#
            ),
        ];
        for text in documents {
            assert_eq!(error_text(&text), expected, "{value:?}: {text}");
        }
    }
    // The grid-only entry names the same set for a 0.3 request.
    let error = decode_request(grid_doc("0.3", r#","operation":"phase""#).as_bytes())
        .expect_err("not an operation of 0.3");
    assert_eq!(encode_error(&error), expected);
    // Not a string, `null` included: wrong-type, at the request's version.
    for (value, sent) in [("1", "a number"), ("null", "nothing"), ("[]", "a list")] {
        assert_eq!(
            error_text(&grid_doc("0.3", &format!(r#","operation":{value}"#))),
            invalid_field(
                "operation",
                "wrong-type",
                &format!("Operation must be text, not {sent}.")
            ),
            "{value}"
        );
    }
}

#[test]
fn a_0_2_request_naming_locate_or_offset_keeps_the_0_2_error_with_or_without_its_fields() {
    let expected = format!(
        r#"{{"kind":"error","version":"0.2","code":"invalid-field","field":"operation","rule":"allowed-value","message":"{THREE_NAMES}"}}"#
    );
    let locate_fields = r#""times":[{"frame":"0"}],"divisions":[5]"#;
    let offset_fields = format!(r#""items":[{}]"#, item(&by("1", "2", "bars")));
    for name in ["locate", "offset"] {
        let own = if name == "locate" {
            locate_fields.to_owned()
        } else {
            offset_fields.clone()
        };
        let documents = [
            // Without the operation's own fields, with them, with the grid's,
            // and with `operation` in every position of the document.
            format!(r#"{{"version":"0.2","operation":"{name}",{TIMELINE}}}"#),
            format!(r#"{{"version":"0.2","operation":"{name}",{TIMELINE},{own}}}"#),
            format!(r#"{{"version":"0.2",{TIMELINE},{own},"operation":"{name}"}}"#),
            format!(r#"{{"version":"0.2",{own},{TIMELINE},"operation":"{name}"}}"#),
            grid_doc("0.2", &format!(r#","operation":"{name}""#)),
            format!(r#"{{"version":"0.2","operation":"{name}","bogus":1}}"#),
        ];
        for text in documents {
            assert_eq!(error_text(&text), expected, "{text}");
        }
    }
    // The 0.2 sets are unchanged: the three operations still decode in 0.2.
    assert!(decode_any_request(grid_doc("0.2", "").as_bytes()).is_ok());
}

#[test]
fn a_0_1_request_naming_any_operation_stays_unknown_field_on_operation() {
    let expected = r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"unknown-field","message":"The request has a field this version does not define: operation."}"#;
    for value in [
        r#""grid""#,
        r#""resolve""#,
        r#""reexpress""#,
        r#""locate""#,
        r#""offset""#,
        r#""phase""#,
        "1",
        "null",
    ] {
        let documents = [
            grid_doc("0.1", &format!(r#","operation":{value}"#)),
            format!(
                r#"{{"version":"0.1","operation":{value},{TIMELINE},"times":[{{"frame":"0"}}]}}"#
            ),
            format!(r#"{{"version":"0.1",{TIMELINE},"operation":{value},"items":[]}}"#),
        ];
        for text in documents {
            assert_eq!(error_text(&text), expected, "{value}: {text}");
        }
    }
}

// ---------------------------------------------------------------------------
// locate: the request shape
// ---------------------------------------------------------------------------

#[test]
fn locate_decodes_both_time_forms_divisions_and_frame_rounding_and_keeps_exact_text() {
    let text = locate_doc(
        &format!(
            r#"{frame},{{"frame":"7","remainder":{rem}}},{{"seconds":{sec}}},{{"frame":"{ABOVE_BOUND}"}}"#,
            frame = frame("4800"),
            rem = fraction("2", "14"),
            sec = fraction("2", "14"),
        ),
        r#","divisions":[5,6,5],"frameRounding":"nearest""#,
    );
    let request = locate_of(&text);
    assert_eq!(request.version.as_str(), "0.3");
    assert_eq!(request.tempo.value, "120");
    assert_eq!(request.sample_rate, WholeNumber::from(48_000_u64));
    assert_eq!(request.divisions.len(), 3, "as supplied, with the repeat");
    assert_eq!(request.frame_rounding.as_deref(), Some("nearest"));
    assert_eq!(request.times.len(), 4);
    assert_eq!(
        request.times.first(),
        Some(&TimeInput::Frame {
            frame: signed_exact("4800"),
            remainder: None
        })
    );
    // A fraction keeps the terms it was written in (D10: reduced in the result).
    assert_eq!(
        request.times.get(1),
        Some(&TimeInput::Frame {
            frame: signed_exact("7"),
            remainder: Some(fraction_input("2", "14"))
        })
    );
    assert_eq!(
        request.times.get(2),
        Some(&TimeInput::Seconds(signed_fraction_input("2", "14")))
    );
    // A frame above 2^127 - 1 survives as text to its limit check.
    assert!(matches!(
        request.times.get(3),
        Some(TimeInput::Frame { frame, .. }) if frame.exceeds_bound()
    ));
    // `divisions` and `frameRounding` are optional; so is a time list's content.
    let bare = locate_of(&locate_doc("", ""));
    assert!(bare.times.is_empty() && bare.divisions.is_empty() && bare.frame_rounding.is_none());
    // Repeats are kept, in order.
    assert_eq!(
        locate_of(&locate_doc(&format!("{0},{0}", frame("1")), ""))
            .times
            .len(),
        2
    );
}

#[test]
fn a_time_needs_exactly_one_form_or_it_is_item_form_at_the_time() {
    let item_form = |index: usize| {
        invalid_field(
            &format!("times[{index}]"),
            "item-form",
            &format!(
                "Times[{index}] must use one form: a frame with an optional remainder, or seconds."
            ),
        )
    };
    let seconds = format!(r#""seconds":{}"#, fraction("1", "10"));
    let remainder = format!(r#""remainder":{}"#, fraction("1", "2"));
    let bad = [
        "{}".to_owned(),
        format!(r#"{{"frame":"1",{seconds}}}"#),
        format!(r#"{{{remainder}}}"#),
        format!(r#"{{{remainder},{seconds}}}"#),
        format!(r#"{{"frame":"1",{remainder},{seconds}}}"#),
    ];
    for time in &bad {
        assert_eq!(error_text(&locate_doc(time, "")), item_form(0), "{time}");
        // At the index of the entry, after good entries.
        let text = locate_doc(&format!("{},{},{}", frame("0"), frame("1"), time), "");
        assert_eq!(error_text(&text), item_form(2), "{time}");
    }
    // The form is judged before the parts of the form.
    let text = locate_doc(&format!(r#"{{"frame":"01",{seconds}}}"#), "");
    assert_eq!(error_text(&text), item_form(0));
    // A time that is not an object is a wrong type at the time.
    assert_eq!(
        error_text(&locate_doc("5", "")),
        invalid_field(
            "times[0]",
            "wrong-type",
            "Times[0] must be an object, not a number."
        )
    );
}

#[test]
fn the_parts_of_a_time_are_canonical_decimal_text_at_their_own_paths() {
    let decimal = |field: &str, message_label: &str| {
        invalid_field(
            field,
            "decimal-text",
            &format!(
                "{message_label} must be written as digits with no sign and no leading zeros, such as 3 or 0."
            ),
        )
    };
    // A signed frame, a plus sign, a leading zero, a decimal point, a space.
    for bad in ["-1", "+1", "01", "1.5", " 1", "1 ", "", "0x1", "1e3"] {
        assert_eq!(
            error_text(&locate_doc(&format!(r#"{{"frame":"{bad}"}}"#), "")),
            decimal("times[0].frame", "Times[0] frame"),
            "frame {bad:?}"
        );
    }
    // A frame that is not text is a wrong type.
    assert_eq!(
        error_text(&locate_doc(r#"{"frame":5}"#, "")),
        invalid_field(
            "times[0].frame",
            "wrong-type",
            "Times[0] frame must be text, not a number."
        )
    );
    // The remainder's and the seconds' parts, numerator first.
    let text = locate_doc(
        &format!(r#"{{"frame":"1","remainder":{}}}"#, fraction("01", "-1")),
        "",
    );
    assert_eq!(
        error_text(&text),
        decimal(
            "times[0].remainder.numerator",
            "Times[0] remainder numerator"
        )
    );
    let text = locate_doc(
        &format!(r#"{{"frame":"1","remainder":{}}}"#, fraction("1", "-1")),
        "",
    );
    assert_eq!(
        error_text(&text),
        decimal(
            "times[0].remainder.denominator",
            "Times[0] remainder denominator"
        )
    );
    // A negative amount of seconds cannot be written: a sign is decimal-text.
    let text = locate_doc(&format!(r#"{{"seconds":{}}}"#, fraction("-1", "2")), "");
    assert_eq!(
        error_text(&text),
        decimal("times[0].seconds.numerator", "Times[0] seconds numerator")
    );
    let text = locate_doc(&format!(r#"{{"seconds":{}}}"#, fraction("1", "01")), "");
    assert_eq!(
        error_text(&text),
        decimal(
            "times[0].seconds.denominator",
            "Times[0] seconds denominator"
        )
    );
    // A missing part is required at its path.
    assert_eq!(
        error_text(&locate_doc(r#"{"seconds":{"numerator":"1"}}"#, "")),
        invalid_field(
            "times[0].seconds.denominator",
            "required",
            "The request has no times[0].seconds.denominator."
        )
    );
}

#[test]
fn locate_keeps_the_counts_ranges_zero_denominators_and_huge_components_for_step_6() {
    // 10,001 times decode: the count is judged by the engine, before any entry.
    let times = vec![frame("0"); limits::POINTS_PER_REQUEST + 1].join(",");
    assert_eq!(locate_of(&locate_doc(&times, "")).times.len(), 10_001);
    // A remainder of 1 or more, a zero denominator, a component of 40 digits and
    // a sample rate above its limit all decode.
    let odd = [
        format!(r#"{{"frame":"1","remainder":{}}}"#, fraction("1", "1")),
        format!(r#"{{"frame":"1","remainder":{}}}"#, fraction("3", "2")),
        format!(r#"{{"seconds":{}}}"#, fraction("1", "0")),
        format!(r#"{{"seconds":{}}}"#, fraction(ABOVE_BOUND, ABOVE_BOUND)),
        frame(ABOVE_BOUND),
    ]
    .join(",");
    let request = locate_of(&locate_doc(&odd, ""));
    assert_eq!(request.times.len(), 5);
    assert!(matches!(
        request.times.get(2),
        Some(TimeInput::Seconds(seconds)) if seconds.denominator.as_str() == "0"
    ));
    assert!(matches!(
        request.times.get(3),
        Some(TimeInput::Seconds(seconds)) if seconds.numerator.exceeds_bound() && seconds.denominator.exceeds_bound()
    ));
    let text = locate_doc("", "").replace("48000", "1000001");
    assert_eq!(
        locate_of(&text).sample_rate,
        WholeNumber::from(1_000_001_u64)
    );
    // The value of divisions and frameRounding is not judged by the decoder.
    let request = locate_of(&locate_doc(
        "",
        r#","divisions":[0,1000001],"frameRounding":"floor""#,
    ));
    assert_eq!(request.divisions.len(), 2);
    assert_eq!(request.frame_rounding.as_deref(), Some("floor"));
}

#[test]
fn locate_unknown_fields_name_the_operation_and_come_in_the_documented_order() {
    let unknown = |path: &str| {
        invalid_field(
            path,
            "unknown-field",
            &format!("The request has a field the locate operation does not define: {path}."),
        )
    };
    // The fields of the other operations are unknown in locate.
    for path in [
        "points",
        "items",
        "startBar",
        "barCount",
        "sampleRates",
        "bogus",
    ] {
        let text = locate_doc("", &format!(r#","{path}":1"#));
        assert_eq!(error_text(&text), unknown(path), "{path}");
    }
    // Root before tempo before meter before times, each entry then its parts.
    let text = r#"{"version":"0.3","operation":"locate","tempo":{"value":"120","note":"quarter","t":1},"meter":{"numerator":4,"denominator":4,"m":1},"beatGrouping":[1,1,1,1],"sampleRate":48000,"times":[{"frame":"1","remainder":{"numerator":"1","denominator":"2","r":1},"x":1}],"root":1}"#;
    assert_eq!(field_of(text), "root");
    let text = text.replace(r#","root":1"#, "");
    assert_eq!(field_of(&text), "tempo.t");
    let text = text.replace(r#","t":1"#, "");
    assert_eq!(field_of(&text), "meter.m");
    let text = text.replace(r#","m":1"#, "");
    assert_eq!(field_of(&text), "times[0].x", "the entry before its parts");
    let text = text.replace(r#","x":1"#, "");
    assert_eq!(field_of(&text), "times[0].remainder.r");
    // Seconds have their own parts; a later entry's unknown field is still found
    // before an earlier entry's shape fault (step 4 before step 5).
    let text = locate_doc(
        r#"{"seconds":{"numerator":"1","denominator":"2","s":1}}"#,
        "",
    );
    assert_eq!(field_of(&text), "times[0].seconds.s");
    let text = locate_doc(r#"{"frame":"01"},{"frame":"1","late":1}"#, "");
    assert_eq!(field_of(&text), "times[1].late");
}

#[test]
fn locate_shape_faults_come_in_the_fixed_order_and_the_lowest_index_wins() {
    // The timeline's fields come before the operation's.
    let text = locate_doc(&frame("01"), "").replace(r#""sampleRate":48000"#, r#""sampleRate":"x""#);
    assert_eq!(field_of(&text), "sampleRate");
    // `times` is required; the other fields are optional.
    let text = format!(r#"{{"version":"0.3","operation":"locate",{TIMELINE}}}"#);
    assert_eq!(
        error_text(&text),
        invalid_field("times", "required", "The request has no times.")
    );
    assert_eq!(
        error_text(&locate_doc("", "").replace(r#""times":[]"#, r#""times":{}"#)),
        invalid_field(
            "times",
            "wrong-type",
            "Times must be a list, not an object."
        )
    );
    // The lowest index of the shape faults wins.
    let text = locate_doc(
        &format!("{},{{\"frame\":\"01\"}},{{\"frame\":\"-1\"}}", frame("0")),
        "",
    );
    assert_eq!(field_of(&text), "times[1].frame");
    // The times come before divisions, which come before frameRounding.
    let text = locate_doc(&frame("01"), r#","divisions":["x"],"frameRounding":1"#);
    assert_eq!(field_of(&text), "times[0].frame");
    let text = locate_doc(&frame("0"), r#","divisions":["x"],"frameRounding":1"#);
    assert_eq!(field_of(&text), "divisions[0]");
    let text = locate_doc(&frame("0"), r#","divisions":[5],"frameRounding":1"#);
    assert_eq!(field_of(&text), "frameRounding");
}

// ---------------------------------------------------------------------------
// offset: the request shape
// ---------------------------------------------------------------------------

#[test]
fn offset_decodes_items_with_every_field_and_keeps_exact_text() {
    let items = [
        item(&by("1", "2", "bars")),
        item(&by("-6", "16", "whole-notes")),
        item(&by("0", "1", "frames")),
        item(&by(&format!("-{BOUND}"), BOUND, "spans")),
        item(&by("5", "1", "seconds")),
    ]
    .join(",");
    let request = offset_of(&offset_doc(
        &items,
        r#","divisions":[3],"frameRounding":"nearest""#,
    ));
    assert_eq!(request.version.as_str(), "0.3");
    assert_eq!(request.items.len(), 5);
    assert_eq!(request.divisions, vec![WholeNumber::from(3_u64)]);
    assert_eq!(request.frame_rounding.as_deref(), Some("nearest"));
    let first = request.items.first().expect("an item");
    assert_eq!(first.from.bar, WholeNumber::from(1_u64));
    assert_eq!(first.from.span, WholeNumber::from(1_u64));
    assert_eq!(first.from.fraction, fraction_input("0", "1"));
    assert_eq!(first.by.unit, "bars");
    assert!(!first.by.amount.numerator.is_negative());
    assert_eq!(first.by.amount.numerator.to_string(), "1");
    assert_eq!(first.by.amount.denominator, exact("2"));
    // A negative, unreduced amount keeps its sign and its terms.
    let second = request.items.get(1).expect("an item");
    assert!(second.by.amount.numerator.is_negative());
    assert_eq!(second.by.amount.numerator.to_string(), "-6");
    assert_eq!(second.by.amount.numerator.magnitude().as_str(), "6");
    assert_eq!(second.by.amount.denominator, exact("16"));
    // Zero is not negative; the magnitude at the bound is kept, one above is flagged.
    let third = request.items.get(2).expect("an item");
    assert!(!third.by.amount.numerator.is_negative());
    assert!(!third.by.amount.numerator.exceeds_bound());
    let fourth = request.items.get(3).expect("an item");
    assert!(fourth.by.amount.numerator.is_negative());
    assert!(!fourth.by.amount.numerator.exceeds_bound());
    let above = offset_of(&offset_doc(
        &item(&by(&format!("-{ABOVE_BOUND}"), "1", "frames")),
        "",
    ));
    assert!(
        above
            .items
            .first()
            .is_some_and(|item| item.by.amount.numerator.exceeds_bound())
    );
    // The unit is kept as written: whether it is one of the five is a value check.
    let beats = offset_of(&offset_doc(&item(&by("1", "1", "beats")), ""));
    assert_eq!(
        beats.items.first().map(|item| item.by.unit.as_str()),
        Some("beats")
    );
    // The five units, spelled as the contract spells them.
    let names: Vec<&str> = DurationUnit::ALL.iter().map(|unit| unit.as_str()).collect();
    assert_eq!(names, ["frames", "seconds", "whole-notes", "bars", "spans"]);
    for unit in DurationUnit::ALL {
        assert_eq!(DurationUnit::from_name(unit.as_str()), Some(unit));
    }
    for bad in [
        "beats",
        "Frames",
        "wholeNotes",
        "whole-note",
        "",
        "ticks",
        "bar",
    ] {
        assert_eq!(DurationUnit::from_name(bad), None, "{bad:?}");
    }
    // No items is a valid request.
    assert!(offset_of(&offset_doc("", "")).items.is_empty());
}

#[test]
fn a_signed_numerator_is_canonical_decimal_text_with_an_optional_minus_sign() {
    let message = "Items[0] amount numerator must be written as digits with an optional minus sign, no leading zeros, such as 3, 0 or -3.";
    for bad in [
        "-0", "+1", "+0", "01", "-01", "--1", "-", "- 1", " 1", "1 ", "1.5", "", "0x1",
    ] {
        assert_eq!(
            error_text(&offset_doc(&item(&by(bad, "1", "frames")), "")),
            invalid_field("items[0].by.amount.numerator", "decimal-text", message),
            "numerator {bad:?}"
        );
    }
    for good in [
        "0",
        "1",
        "-1",
        "12",
        "-12",
        "-170141183460469231731687303715884105727",
    ] {
        assert!(
            decode_any_request(offset_doc(&item(&by(good, "1", "frames")), "").as_bytes()).is_ok(),
            "numerator {good:?}"
        );
    }
    // The parser itself, apart from the decoder.
    assert_eq!(SignedExactText::parse("-0"), None);
    assert_eq!(SignedExactText::parse("+1"), None);
    assert_eq!(SignedExactText::parse("-"), None);
    assert!(SignedExactText::parse("-5").is_some_and(|value| value.is_negative()));
    assert!(SignedExactText::parse("5").is_some_and(|value| !value.is_negative()));
    assert!(SignedExactText::parse("0").is_some_and(|value| !value.is_negative()));
    // The denominator is unsigned: a minus sign is `decimal-text` with the unsigned wording.
    assert_eq!(
        error_text(&offset_doc(&item(&by("1", "-1", "frames")), "")),
        invalid_field(
            "items[0].by.amount.denominator",
            "decimal-text",
            "Items[0] amount denominator must be written as digits with no sign and no leading zeros, such as 3 or 0."
        )
    );
    // A numerator that is not text is a wrong type.
    let text = offset_doc(
        &item(r#"{"amount":{"numerator":1,"denominator":"1"},"unit":"frames"}"#),
        "",
    );
    assert_eq!(
        error_text(&text),
        invalid_field(
            "items[0].by.amount.numerator",
            "wrong-type",
            "Items[0] amount numerator must be text, not a number."
        )
    );
}

#[test]
fn a_missing_by_and_the_missing_or_mistyped_parts_of_an_item_are_refused_at_their_paths() {
    // `by` is required, at `items[i].by`, in the wording of the contract.
    let text = offset_doc(&format!(r#"{{"from":{}}}"#, origin()), "");
    assert_eq!(
        error_text(&text),
        invalid_field("items[0].by", "required", "Items[0] is missing by.")
    );
    let text = offset_doc(
        &format!(
            "{},{{\"from\":{}}}",
            item(&by("1", "1", "frames")),
            origin()
        ),
        "",
    );
    assert_eq!(field_of(&text), "items[1].by");
    // `from` is required, and comes first.
    let text = offset_doc(&format!(r#"{{"by":{}}}"#, by("1", "1", "frames")), "");
    assert_eq!(
        error_text(&text),
        invalid_field(
            "items[0].from",
            "required",
            "The request has no items[0].from."
        )
    );
    assert_eq!(field_of(&offset_doc("{}", "")), "items[0].from");
    // The parts of `by`: amount, then unit.
    let text = offset_doc(&item(r#"{"unit":"frames"}"#), "");
    assert_eq!(
        error_text(&text),
        invalid_field(
            "items[0].by.amount",
            "required",
            "The request has no items[0].by.amount."
        )
    );
    let text = offset_doc(
        &item(&format!(r#"{{"amount":{}}}"#, fraction("1", "1"))),
        "",
    );
    assert_eq!(
        error_text(&text),
        invalid_field(
            "items[0].by.unit",
            "required",
            "The request has no items[0].by.unit."
        )
    );
    // Wrong types: the item, `by`, the amount, the unit.
    assert_eq!(
        error_text(&offset_doc("[]", "")),
        invalid_field(
            "items[0]",
            "wrong-type",
            "Items[0] must be an object, not a list."
        )
    );
    let text = offset_doc(&format!(r#"{{"from":{},"by":"1"}}"#, origin()), "");
    assert_eq!(
        error_text(&text),
        invalid_field(
            "items[0].by",
            "wrong-type",
            "Items[0] by must be an object, not text."
        )
    );
    let text = offset_doc(&item(r#"{"amount":1,"unit":"frames"}"#), "");
    assert_eq!(
        error_text(&text),
        invalid_field(
            "items[0].by.amount",
            "wrong-type",
            "Items[0] amount must be an object, not a number."
        )
    );
    let text = offset_doc(
        &item(&format!(r#"{{"amount":{},"unit":5}}"#, fraction("1", "1"))),
        "",
    );
    assert_eq!(
        error_text(&text),
        invalid_field(
            "items[0].by.unit",
            "wrong-type",
            "Items[0] unit must be text, not a number."
        )
    );
    // The coordinate's parts have their 0.2 rules at `items[i].from…`.
    let text = offset_doc(
        &format!(
            r#"{{"from":{{"bar":1,"span":1,"fraction":{}}},"by":{}}}"#,
            fraction("01", "1"),
            by("1", "1", "frames")
        ),
        "",
    );
    assert_eq!(
        error_text(&text),
        invalid_field(
            "items[0].from.fraction.numerator",
            "decimal-text",
            "Items[0] from fraction numerator must be written as digits with no sign and no leading zeros, such as 3 or 0."
        )
    );
}

#[test]
fn offset_unknown_fields_name_the_operation_and_come_in_the_documented_order() {
    let unknown = |path: &str| {
        invalid_field(
            path,
            "unknown-field",
            &format!("The request has a field the offset operation does not define: {path}."),
        )
    };
    for path in ["times", "points", "startBar", "sampleRates", "bogus"] {
        let text = offset_doc("", &format!(r#","{path}":1"#));
        assert_eq!(error_text(&text), unknown(path), "{path}");
    }
    // Each entry, then `from`, its `fraction`, then `by` and its `amount`; and an
    // unknown field of a later item comes before a shape fault of an earlier one.
    let make = |entry: &str| offset_doc(entry, "");
    let all = r#"{"from":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1","f":1},"c":1},"by":{"amount":{"numerator":"1","denominator":"1","a":1},"unit":"frames","u":1},"x":1}"#;
    assert_eq!(field_of(&make(all)), "items[0].x");
    let all = all.replace(r#","x":1"#, "");
    assert_eq!(field_of(&make(&all)), "items[0].from.c");
    let all = all.replace(r#","c":1"#, "");
    assert_eq!(field_of(&make(&all)), "items[0].from.fraction.f");
    let all = all.replace(r#","f":1"#, "");
    assert_eq!(field_of(&make(&all)), "items[0].by.u");
    let all = all.replace(r#","u":1"#, "");
    assert_eq!(field_of(&make(&all)), "items[0].by.amount.a");
    let late = format!(
        r#"{{"from":{},"by":{{"amount":{},"unit":5}}}},{{"from":{},"by":{},"late":1}}"#,
        origin(),
        fraction("1", "1"),
        origin(),
        by("1", "1", "frames")
    );
    assert_eq!(field_of(&make(&late)), "items[1].late");
}

#[test]
fn offset_shape_faults_come_before_value_faults_and_the_lowest_index_wins() {
    // `items` is required.
    let text = format!(r#"{{"version":"0.3","operation":"offset",{TIMELINE}}}"#);
    assert_eq!(
        error_text(&text),
        invalid_field("items", "required", "The request has no items.")
    );
    // A shape fault of a later item is found before a value fault (a unit that is
    // not one of the five) of an earlier one: the decoder keeps the unit for step 6.
    let items = format!(
        "{},{}",
        item(&by("1", "1", "beats")),
        item(&by("+1", "1", "frames"))
    );
    assert_eq!(
        field_of(&offset_doc(&items, "")),
        "items[1].by.amount.numerator"
    );
    // Among shape faults the lowest index wins.
    let items = format!(
        "{},{},{}",
        item(&by("1", "1", "frames")),
        item(&by("-0", "1", "frames")),
        item(&by("+1", "1", "frames"))
    );
    assert_eq!(
        field_of(&offset_doc(&items, "")),
        "items[1].by.amount.numerator"
    );
    // Within an item: from.bar, from.span, from.fraction parts, then by.
    let item_with = |bar: &str, span: &str, numerator: &str, amount: &str, unit: &str| {
        format!(
            r#"{{"from":{{"bar":{bar},"span":{span},"fraction":{{"numerator":"{numerator}","denominator":"1"}}}},"by":{{"amount":{{"numerator":"{amount}","denominator":"1"}},"unit":{unit}}}}}"#
        )
    };
    let all_bad = item_with("1.5", r#""x""#, "01", "+1", "5");
    assert_eq!(field_of(&offset_doc(&all_bad, "")), "items[0].from.bar");
    let all_bad = item_with("1", r#""x""#, "01", "+1", "5");
    assert_eq!(field_of(&offset_doc(&all_bad, "")), "items[0].from.span");
    let all_bad = item_with("1", "1", "01", "+1", "5");
    assert_eq!(
        field_of(&offset_doc(&all_bad, "")),
        "items[0].from.fraction.numerator"
    );
    let all_bad = item_with("1", "1", "0", "+1", "5");
    assert_eq!(
        field_of(&offset_doc(&all_bad, "")),
        "items[0].by.amount.numerator"
    );
    let all_bad = item_with("1", "1", "0", "1", "5");
    assert_eq!(field_of(&offset_doc(&all_bad, "")), "items[0].by.unit");
    // Items come before divisions, which come before frameRounding.
    let text = offset_doc(
        &item(&by("+1", "1", "frames")),
        r#","divisions":["x"],"frameRounding":1"#,
    );
    assert_eq!(field_of(&text), "items[0].by.amount.numerator");
    let text = offset_doc(
        &item(&by("1", "1", "frames")),
        r#","divisions":["x"],"frameRounding":1"#,
    );
    assert_eq!(field_of(&text), "divisions[0]");
    let text = offset_doc(
        &item(&by("1", "1", "frames")),
        r#","divisions":[5],"frameRounding":1"#,
    );
    assert_eq!(field_of(&text), "frameRounding");
}

#[test]
fn the_decoder_keeps_what_the_byte_cap_lets_through_for_the_count_check_of_step_6() {
    // The item cap (10,000 entries, `points-per-request`) and the encoded byte
    // cap (1,048,576 bytes, `request-bytes`) are distinct. 10,001 times are 13
    // bytes each at least, so they fit the byte cap and the decoder keeps them
    // for the engine's count check.
    let times = vec![frame("0"); limits::POINTS_PER_REQUEST + 1].join(",");
    assert_eq!(locate_of(&locate_doc(&times, "")).times.len(), 10_001);
    // An `offset` item is at least 140 bytes, so 10,001 of them can never be
    // encoded under the byte cap: that request is `request-bytes` and the item
    // cap is only reachable through the typed API. The decoder keeps the most
    // that fits (7,000 items here).
    let minimal = item(&by("0", "1", "bars"));
    let fits = vec![minimal.clone(); 7_000].join(",");
    assert_eq!(offset_of(&offset_doc(&fits, "")).items.len(), 7_000);
    let too_many = vec![minimal; limits::POINTS_PER_REQUEST + 1].join(",");
    let text = offset_doc(&too_many, "");
    assert!(text.len() > limits::REQUEST_BYTES, "{} bytes", text.len());
    assert_eq!(
        error_of(&text)
            .limit
            .as_ref()
            .map(|limit| limit.name.as_str()),
        Some("request-bytes")
    );
    // A coordinate out of range, a zero denominator, a remainder-like fraction of
    // 1 or more and an amount above the bound all decode.
    let odd = [
        format!(
            r#"{{"from":{{"bar":1010001,"span":99,"fraction":{}}},"by":{}}}"#,
            fraction("1", "1"),
            by("1", "0", "frames")
        ),
        item(&by(&format!("-{ABOVE_BOUND}"), ABOVE_BOUND, "bars")),
    ]
    .join(",");
    assert_eq!(offset_of(&offset_doc(&odd, "")).items.len(), 2);
    // The wording of the count error for the new operations.
    for (field, expected) in [
        (
            "times",
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"times","limit":{"name":"points-per-request","value":"10000"},"message":"The request lists more than 10000 entries."}"#,
        ),
        (
            "items",
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"items","limit":{"name":"points-per-request","value":"10000"},"message":"The request lists more than 10000 entries."}"#,
        ),
    ] {
        assert_eq!(
            encode_error(&ContractError::entries_per_request(field)),
            expected
        );
    }
    // The 0.2 wording for `points` is untouched.
    assert_eq!(
        ContractError::points_per_request().message,
        "The request lists more than 10000 points."
    );
}

// ---------------------------------------------------------------------------
// D2: the version an error carries, and the supported list
// ---------------------------------------------------------------------------

#[test]
fn an_error_found_after_the_version_is_identified_as_0_3_carries_0_3() {
    let documents = [
        // step 3b
        grid_doc("0.3", r#","operation":"phase""#),
        grid_doc("0.3", r#","operation":2"#),
        // step 4, in each operation
        grid_doc("0.3", r#","bogus":1"#),
        locate_doc("", r#","points":[]"#),
        offset_doc("", r#","points":[]"#),
        // step 5, in each operation
        grid_doc("0.3", "").replace(r#""sampleRate":48000"#, r#""sampleRate":"x""#),
        grid_doc("0.3", "").replace(r#""startBar":1,"#, ""),
        locate_doc("{}", ""),
        locate_doc(r#"{"frame":"-1"}"#, ""),
        offset_doc("{}", ""),
        offset_doc(&item(&by("-0", "1", "frames")), ""),
        format!(r#"{{"version":"0.3","operation":"resolve",{TIMELINE},"points":[1]}}"#),
        format!(
            r#"{{"version":"0.3","operation":"reexpress",{TIMELINE},"points":[{{}}],"sampleRates":[1]}}"#
        ),
    ];
    for text in &documents {
        let error = error_of(text);
        assert_eq!(error.version, "0.3", "{text}");
        assert!(error.requested_version.is_none(), "{text}");
        assert!(
            encode_error(&error).starts_with(r#"{"kind":"error","version":"0.3","#),
            "{text}"
        );
    }
    // The version of an error is the request's own version in 0.2 and 0.1 as well.
    assert_eq!(error_of(&grid_doc("0.2", r#","bogus":1"#)).version, "0.2");
    assert_eq!(error_of(&grid_doc("0.1", r#","bogus":1"#)).version, "0.1");
}

#[test]
fn an_error_found_before_the_version_is_identified_carries_0_1_and_so_does_the_fallback() {
    let mut oversized = br#"{"version":"0.3"}"#.to_vec();
    oversized.resize(limits::REQUEST_BYTES + 1, b' ');
    let deep = format!(
        r#"{{"version":"0.3","a":{}{}}}"#,
        "[".repeat(70),
        "]".repeat(70)
    );
    let before: Vec<(&str, Vec<u8>)> = vec![
        ("request-bytes", oversized),
        ("empty", Vec::new()),
        (
            "not-utf-8",
            b"{\"version\":\"0.3\",\"x\":\"\xff\"}".to_vec(),
        ),
        ("not-json", br#"{"version":"#.to_vec()),
        ("nesting", deep.into_bytes()),
        (
            "duplicate",
            br#"{"version":"0.3","operation":"locate","operation":"locate"}"#.to_vec(),
        ),
        ("not-an-object", b"[]".to_vec()),
        ("no version", br#"{"operation":"locate"}"#.to_vec()),
        (
            "version type",
            br#"{"version":0.3,"operation":"locate"}"#.to_vec(),
        ),
        (
            "version format",
            br#"{"version":"v3","operation":"locate"}"#.to_vec(),
        ),
        (
            "unsupported 0.9",
            br#"{"version":"0.9","operation":"locate"}"#.to_vec(),
        ),
        (
            "unsupported 1.0",
            br#"{"version":"1.0","operation":"offset"}"#.to_vec(),
        ),
    ];
    for (name, input) in before {
        let error = decode_any_request(&input).expect_err(name);
        assert_eq!(error.version, "0.1", "{name}");
    }
    // The constructors with no request, and the encoder's fallback text, stay 0.1.
    assert_eq!(ContractError::engine_failure().version, "0.1");
    assert_eq!(ContractError::unexpected_argument().version, "0.1");
    assert_eq!(ContractError::wasm_start_failure().version, "0.1");
    assert_eq!(ContractError::before_origin("items[0].by").version, "0.1");
    // `at_version` is how the decoder moves an identified error to 0.3.
    let moved = ContractError::before_origin("items[0].by")
        .at_version(&ContractVersion::parse("0.3").expect("0.3"));
    assert_eq!(moved.version, "0.3");
}

#[test]
fn every_unsupported_version_lists_the_eight_supported_versions_with_the_envelope_version_0_1() {
    for requested in ["99.0", "0.9", "1.0", "0.10", "0.30", "0.03"] {
        let text = format!(r#"{{"version":"{requested}"}}"#);
        assert_eq!(
            error_text(&text),
            format!(
                r#"{{"kind":"error","version":"0.1","requestedVersion":"{requested}","code":"unsupported-version","message":"Contract version {requested} is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}}"#
            ),
            "{requested}"
        );
        // Whatever else the request holds: the version is judged first.
        let with_operation =
            format!(r#"{{"version":"{requested}","operation":"locate","bogus":1}}"#);
        assert_eq!(
            error_of(&with_operation).code,
            ErrorCode::UnsupportedVersion
        );
        // The grid-only entry agrees.
        assert_eq!(
            decode_request(text.as_bytes()).expect_err("unsupported"),
            error_of(&text)
        );
    }
    // A version that is not major.minor is `version-format`, not unsupported.
    for malformed in ["99", "v1", "0.3.1", "0.", ""] {
        let text = format!(r#"{{"version":"{malformed}"}}"#);
        assert_eq!(
            error_of(&text).rule.as_deref(),
            Some("version-format"),
            "{malformed:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Results
// ---------------------------------------------------------------------------

fn fraction_of(numerator: &str, denominator: &str) -> Fraction {
    Fraction {
        numerator: numerator.to_owned(),
        denominator: denominator.to_owned(),
    }
}

fn signed(numerator: &str, denominator: &str) -> SignedFraction {
    SignedFraction {
        numerator: numerator.to_owned(),
        denominator: denominator.to_owned(),
    }
}

fn position(
    bar: i64,
    span: u64,
    frame: &str,
    divisions: Vec<u64>,
    nearest: Option<&str>,
) -> Position {
    Position {
        coordinate: MusicalCoordinate {
            bar,
            span,
            fraction: fraction_of("0", "1"),
        },
        time: FramePosition {
            frame: frame.to_owned(),
            remainder: fraction_of("0", "1"),
        },
        elapsed_seconds: fraction_of("0", "1"),
        frames: vec![frame.to_owned()],
        nearest_frame: nearest.map(str::to_owned),
        divisions,
    }
}

fn unavailable(division: u64, span: u64) -> UnavailableSpan {
    UnavailableSpan {
        division,
        span,
        first_bar: None,
        last_bar: None,
        reason: "step-shorter-than-one-frame".to_owned(),
        frames_per_step: fraction_of("24000", "24001"),
    }
}

#[test]
fn a_locate_result_encodes_compactly_in_field_order_and_round_trips() {
    let result = LocateResult {
        version: "0.3".to_owned(),
        located: vec![
            LocatedTime {
                point: position(1, 1, "20000", vec![], None),
                nearest_tick: Some(position(1, 2, "24000", vec![3], None)),
                residual: Some(signed("-4000", "1")),
            },
            LocatedTime {
                point: position(1, 1, "0", vec![3], None),
                nearest_tick: Some(position(1, 1, "0", vec![3], None)),
                residual: Some(signed("0", "1")),
            },
        ],
        unavailable_spans: vec![unavailable(24_001, 1)],
    };
    let text = encode_answer(&Answer::Locate(result.clone()));
    assert!(
        text.starts_with(
            r#"{"kind":"locate-result","version":"0.3","located":[{"point":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"20000","#
        ),
        "{text}"
    );
    assert!(text.contains(r#""divisions":[]},"nearestTick":{"coordinate":{"bar":1,"span":2,"#));
    assert!(text.contains(r#""residual":{"numerator":"-4000","denominator":"1"}}"#));
    assert!(text.ends_with(r#""unavailableSpans":[{"division":24001,"span":1,"reason":"step-shorter-than-one-frame","framesPerStep":{"numerator":"24000","denominator":"24001"}}]}"#));
    assert!(!text.contains(['\n', ' ']), "compact");
    assert_eq!(
        decode_answer(&text),
        Ok(AnswerOutcome::Answer(Answer::Locate(result.clone())))
    );
    // Order and repeats survive; the encoding is the same through `From`.
    assert_eq!(encode_answer(&Answer::from(result.clone())), text);
    assert_eq!(
        encode_answer_outcome(&Ok(Answer::Locate(result))),
        text,
        "the outcome writer adds no newline: the runner adds it"
    );
}

#[test]
fn nearest_tick_and_residual_are_present_together_and_only_when_there_is_a_tick() {
    let without = LocatedTime {
        point: position(2, 1, "96000", vec![], Some("96000")),
        nearest_tick: None,
        residual: None,
    };
    let result = LocateResult {
        version: "0.3".to_owned(),
        located: vec![without.clone(), without],
        unavailable_spans: Vec::new(),
    };
    let text = encode_answer(&Answer::Locate(result.clone()));
    assert!(
        !text.contains("nearestTick") && !text.contains("residual"),
        "{text}"
    );
    assert!(text.contains(r#""nearestFrame":"96000""#));
    // `divisions` and `unavailableSpans` are always written, even when empty.
    assert!(text.contains(r#""divisions":[]"#));
    assert!(text.ends_with(r#""unavailableSpans":[]}"#));
    assert_eq!(
        decode_answer(&text),
        Ok(AnswerOutcome::Answer(Answer::Locate(result)))
    );
    // No times is a valid result.
    assert_eq!(
        encode_answer(&Answer::Locate(LocateResult {
            version: "0.3".to_owned(),
            located: Vec::new(),
            unavailable_spans: Vec::new(),
        })),
        r#"{"kind":"locate-result","version":"0.3","located":[],"unavailableSpans":[]}"#
    );
}

#[test]
fn an_offset_result_has_the_shape_of_a_resolve_result_and_round_trips() {
    let result = OffsetResult {
        version: "0.3".to_owned(),
        points: vec![
            position(2, 1, "96000", vec![], None),
            position(1, 1, "0", vec![5], None),
            position(2, 1, "96000", vec![], None),
        ],
        unavailable_spans: vec![unavailable(24_001, 2)],
    };
    let text = encode_answer(&Answer::Offset(result.clone()));
    assert!(text.starts_with(
        r#"{"kind":"offset-result","version":"0.3","points":[{"coordinate":{"bar":2,"#
    ));
    assert!(text.ends_with(r#""unavailableSpans":[{"division":24001,"span":2,"reason":"step-shorter-than-one-frame","framesPerStep":{"numerator":"24000","denominator":"24001"}}]}"#));
    let Ok(AnswerOutcome::Answer(Answer::Offset(back))) = decode_answer(&text) else {
        panic!("an offset result");
    };
    assert_eq!(back, result, "order and repeats are kept");
    assert_eq!(
        encode_answer(&Answer::Offset(OffsetResult {
            version: "0.3".to_owned(),
            points: Vec::new(),
            unavailable_spans: Vec::new(),
        })),
        r#"{"kind":"offset-result","version":"0.3","points":[],"unavailableSpans":[]}"#
    );
}

#[test]
fn the_answer_decoder_reads_the_new_kinds_ignores_unknown_fields_and_refuses_the_rest() {
    let open = r#"{"kind":"locate-result","version":"0.3","located":[],"unavailableSpans":[],"addedLater":true}"#;
    assert!(matches!(
        decode_answer(open),
        Ok(AnswerOutcome::Answer(Answer::Locate(_)))
    ));
    let open = r#"{"kind":"offset-result","version":"0.3","points":[],"unavailableSpans":[],"addedLater":1}"#;
    assert!(matches!(
        decode_answer(open),
        Ok(AnswerOutcome::Answer(Answer::Offset(_)))
    ));
    // A located entry needs its point; a residual needs numbers as text.
    assert!(
        decode_answer(
            r#"{"kind":"locate-result","version":"0.3","located":[{}],"unavailableSpans":[]}"#
        )
        .is_err()
    );
    assert!(decode_answer(r#"{"kind":"locate-result","version":"0.3"}"#).is_err());
    assert!(decode_answer(r#"{"kind":"offset-result","version":"0.3"}"#).is_err());
    assert!(decode_answer(r#"{"kind":"phase-result","version":"0.3"}"#).is_err());
    // An error reads as before, with the new rule.
    let error = ContractError::before_origin("items[0].by")
        .at_version(&ContractVersion::parse("0.3").expect("0.3"));
    assert_eq!(
        decode_answer(&encode_error(&error)),
        Ok(AnswerOutcome::Error(error))
    );
}

#[test]
fn a_signed_fraction_writes_its_minus_sign_and_nothing_else() {
    let negative = signed("-3", "8");
    assert_eq!(
        serde_json::to_string(&negative).expect("JSON"),
        r#"{"numerator":"-3","denominator":"8"}"#
    );
    assert_eq!(
        serde_json::from_str::<SignedFraction>(r#"{"numerator":"-3","denominator":"8"}"#)
            .expect("a signed fraction"),
        negative
    );
    assert_eq!(
        serde_json::to_string(&signed("0", "1")).expect("JSON"),
        r#"{"numerator":"0","denominator":"1"}"#
    );
}

// ---------------------------------------------------------------------------
// The new wording
// ---------------------------------------------------------------------------

#[test]
fn the_constructors_of_the_new_rules_carry_the_documented_wording() {
    let cases: Vec<(ContractError, &str)> = vec![
        (
            ContractError::before_origin("items[0].by"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[0].by","rule":"before-origin","message":"Items[0] offset lands before the start of bar 1."}"#,
        ),
        (
            ContractError::before_origin("items[12].by"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[12].by","rule":"before-origin","message":"Items[12] offset lands before the start of bar 1."}"#,
        ),
        (
            ContractError::located_bar_limit("times[0]"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"times[0]","limit":{"name":"bar-number","value":"1010000"},"message":"Times[0] is in a bar above 1010000."}"#,
        ),
        (
            ContractError::tick_bar_limit("times[3]"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"times[3]","limit":{"name":"bar-number","value":"1010000"},"message":"The nearest tick of times[3] is in a bar above 1010000."}"#,
        ),
        (
            ContractError::offset_bar_limit("items[0].by"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"items[0].by","limit":{"name":"bar-number","value":"1010000"},"message":"Items[0] offset lands in a bar above 1010000."}"#,
        ),
        (
            ContractError::entries_per_request("items"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"items","limit":{"name":"points-per-request","value":"10000"},"message":"The request lists more than 10000 entries."}"#,
        ),
        (
            ContractError::required("items[2].by"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[2].by","rule":"required","message":"Items[2] is missing by."}"#,
        ),
        (
            ContractError::required("items[2].from"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[2].from","rule":"required","message":"The request has no items[2].from."}"#,
        ),
        (
            ContractError::item_form("times[1]"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"times[1]","rule":"item-form","message":"Times[1] must use one form: a frame with an optional remainder, or seconds."}"#,
        ),
        (
            ContractError::item_form("points[7]"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"points[7]","rule":"item-form","message":"Points[7] must have exactly one of coordinate and frame."}"#,
        ),
        (
            ContractError::signed_decimal_text("items[0].by.amount.numerator"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[0].by.amount.numerator","rule":"decimal-text","message":"Items[0] amount numerator must be written as digits with an optional minus sign, no leading zeros, such as 3, 0 or -3."}"#,
        ),
        (
            ContractError::decimal_text("times[0].frame"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"times[0].frame","rule":"decimal-text","message":"Times[0] frame must be written as digits with no sign and no leading zeros, such as 3 or 0."}"#,
        ),
        (
            ContractError::fraction_range("times[0].remainder"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"times[0].remainder","rule":"allowed-range","message":"Times[0] remainder must be at least 0 and below 1."}"#,
        ),
        (
            ContractError::fraction_range("items[1].from.fraction"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[1].from.fraction","rule":"allowed-range","message":"Items[1] from fraction must be at least 0 and less than 1."}"#,
        ),
        (
            ContractError::positive_whole_number("times[0].seconds.denominator"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"times[0].seconds.denominator","rule":"positive-whole-number","message":"Times[0] seconds denominator must be a whole number of 1 or more."}"#,
        ),
        (
            ContractError::positive_whole_number("items[0].by.amount.denominator"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[0].by.amount.denominator","rule":"positive-whole-number","message":"Items[0] amount denominator must be a whole number of 1 or more."}"#,
        ),
        (
            ContractError::allowed_value("items[0].by.unit"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[0].by.unit","rule":"allowed-value","message":"Items[0] unit must be one of frames, seconds, whole-notes, bars or spans."}"#,
        ),
        (
            ContractError::unrepresentable_at("items[0]"),
            r#"{"kind":"error","version":"0.1","code":"unrepresentable-value","field":"items[0]","rule":"exact-value-bound","limit":{"name":"exact-integer-magnitude","value":"170141183460469231731687303715884105727"},"message":"A required exact value is too large to represent."}"#,
        ),
        (
            ContractError::unknown_field_for(Operation::Locate, "points"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"points","rule":"unknown-field","message":"The request has a field the locate operation does not define: points."}"#,
        ),
        (
            ContractError::unknown_field_for(Operation::Offset, "items[0].by.x"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[0].by.x","rule":"unknown-field","message":"The request has a field the offset operation does not define: items[0].by.x."}"#,
        ),
        (
            ContractError::operation_allowed_value(),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve or reexpress."}"#,
        ),
        (
            ContractError::operation_allowed_value_in(&ContractVersion::parse("0.3").expect("0.3")),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate or offset."}"#,
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(encode_error(&error), expected);
    }
    // The 0.2 wording of the allowed-value check on `operation` is untouched for 0.2.
    assert_eq!(
        ContractError::operation_allowed_value_in(&ContractVersion::parse("0.2").expect("0.2")),
        ContractError::operation_allowed_value()
    );
    // The new rule is an `invalid-field` rule; no new limit name exists.
    assert_eq!(
        ContractError::before_origin("items[0].by").code,
        ErrorCode::InvalidField
    );
    assert_eq!(limits::BAR_NUMBER, 1_010_000);
    assert_eq!(limits::POINTS_PER_REQUEST, 10_000);
}

// ---------------------------------------------------------------------------
// The raw cases of the new rules
// ---------------------------------------------------------------------------

/// The new raw cases the shared decoder itself answers.
const DECODER_CASES: [&str; 10] = [
    "locate-item-form",
    "locate-negative-frame",
    "locate-field-from-resolve",
    "offset-amount-plus-sign",
    "offset-amount-negative-zero",
    "offset-missing-by",
    "operation-not-in-0-3",
    "operation-offset-in-0-2-request",
    "operation-locate-in-0-1-request",
    "unsupported-version-0-9",
];

/// The new raw cases that pass the decoder and are refused at steps 6 and 7,
/// each with the constructor that builds its recorded error and the version the
/// engine moves it to.
fn engine_cases() -> Vec<(&'static str, ContractError)> {
    let zero_three = ContractVersion::parse("0.3").expect("0.3");
    vec![
        (
            "locate-remainder-not-below-one",
            ContractError::fraction_range("times[0].remainder"),
        ),
        (
            "locate-seconds-denominator-zero",
            ContractError::denominator_positive("times[0].seconds.denominator"),
        ),
        (
            "locate-bar-beyond-the-limit",
            ContractError::located_bar_limit("times[0]"),
        ),
        (
            "quantize-tick-beyond-the-bar-limit",
            ContractError::tick_bar_limit("times[0]"),
        ),
        (
            "offset-before-origin",
            ContractError::before_origin("items[0].by"),
        ),
        (
            "offset-bar-beyond-the-limit",
            ContractError::offset_bar_limit("items[0].by"),
        ),
        (
            "offset-unit-not-allowed",
            ContractError::allowed_value("items[0].by.unit"),
        ),
        (
            "locate-output-beyond-bound",
            ContractError::unrepresentable_at("times[0]"),
        ),
        (
            "offset-target-beyond-bound",
            ContractError::unrepresentable_at("items[0]"),
        ),
        (
            "grid-0-3-error-carries-0-3",
            ContractError::positive_whole_number("startBar"),
        ),
    ]
    .into_iter()
    .map(|(name, error)| (name, error.at_version(&zero_three)))
    .collect()
}

fn raw_case(name: &str) -> RawInputCase {
    let path = format!("{FIXTURES}/raw/{name}.json");
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    parse_raw_input_case(&text).unwrap_or_else(|error| panic!("{path}: {error:?}"))
}

#[test]
fn the_decoder_returns_exactly_the_recorded_error_of_each_decoder_level_new_raw_case() {
    for name in DECODER_CASES {
        let case = raw_case(name);
        assert_eq!(case.name, name);
        let error = decode_any_request(&case.input.to_bytes()).expect_err(name);
        assert_eq!(error, case.expected, "{name}");
        assert_eq!(encode_error(&error), encode_error(&case.expected), "{name}");
    }
    // The five-name message of the draft, word for word.
    assert_eq!(
        raw_case("operation-not-in-0-3").expected.message,
        FIVE_NAMES
    );
    // The gating cases: 0.1 and 0.2 keep their own error documents.
    assert_eq!(
        raw_case("operation-locate-in-0-1-request").expected.version,
        "0.1"
    );
    assert_eq!(
        raw_case("operation-offset-in-0-2-request").expected.version,
        "0.2"
    );
    assert_eq!(
        raw_case("operation-offset-in-0-2-request").expected.message,
        THREE_NAMES
    );
    // The one changed existing case lists the eight versions.
    let case = raw_case("version-99-0");
    assert_eq!(
        case.expected.supported_versions.as_deref(),
        Some(
            &[
                "0.1".to_owned(),
                "0.2".to_owned(),
                "0.3".to_owned(),
                "0.4".to_owned(),
                "0.5".to_owned(),
                "0.6".to_owned(),
                "0.7".to_owned(),
                "0.8".to_owned()
            ][..]
        )
    );
    assert_eq!(
        case.expected.message,
        "Contract version 99.0 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8."
    );
    assert_eq!(case.expected.version, "0.1");
    assert_eq!(
        decode_any_request(&case.input.to_bytes()),
        Err(case.expected)
    );
    // `0.9` is unsupported and stays so now that 0.4 ships.
    assert_eq!(
        raw_case("unsupported-version-0-9")
            .expected
            .requested_version
            .as_deref(),
        Some("0.9")
    );
}

#[test]
fn the_engine_level_new_raw_cases_pass_the_decoder_and_record_the_constructors_wording() {
    let cases = engine_cases();
    assert_eq!(
        cases.len() + DECODER_CASES.len(),
        20,
        "the 20 new raw cases"
    );
    for (name, constructed) in cases {
        let case = raw_case(name);
        assert_eq!(case.name, name);
        let decoded = decode_any_request(&case.input.to_bytes());
        assert!(
            decoded.is_ok(),
            "{name} is a value fault, not a shape fault: {decoded:?}"
        );
        assert_eq!(
            case.expected, constructed,
            "{name}: the recorded error is what the contract's constructor builds"
        );
        assert_eq!(case.expected.version, "0.3", "{name}");
    }
}

#[test]
fn the_new_raw_case_of_the_off_by_one_bound_pins_its_own_component() {
    // A written component at the bound decodes; one above decodes too (it is a
    // value check), and the recorded cases of the bound hold the bound's text.
    for name in ["locate-output-beyond-bound", "offset-target-beyond-bound"] {
        let case = raw_case(name);
        let limit = case.expected.limit.as_ref().expect("a limit");
        assert_eq!(limit.name, "exact-integer-magnitude");
        assert_eq!(limit.value, BOUND);
        assert_eq!(case.expected.code, ErrorCode::UnrepresentableValue);
    }
}
