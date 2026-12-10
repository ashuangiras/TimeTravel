//! Tests for contract 0.4 at the contract layer: the version gate, the five new
//! request shapes (`window`, `count`, `phase`, `unphase`, `coincidence`), the
//! shared input types (`InstantInput`, `CycleLengthInput`, `WindowSpec`,
//! `Assign`), the order of the decoder's checks (contract 2.8), the five result
//! kinds and their compact encoding, the new wording, limits and rule, and every
//! committed 0.4 fixture. Written before the behaviour.
//!
//! The decoder checks steps 1 to 5 only. The window's order and endpoint, the
//! size of a window, a zero cycle length, a phase of 1, the units, the counts of
//! `cycleLengths`, `points` and `items`, `count`'s range, the bar of an instant,
//! the origin, `unit-mix` and every exact bound are step 6 and 7 checks that the
//! engine owns, because they need the timeline (the meter, the sample rate, the
//! end of bar 1,010,000). So these tests show that the decoder KEEPS such values
//! and does not refuse them, and that the contract crate builds the engine's
//! errors with the wording of `fixtures/derivation/MESSAGES.md`.
//!
//! **`unit-mix`.** The contract crate defines the rule name and its message
//! (`ContractError::unit_mix`); the engine RAISES it (it needs the beat spans of
//! the meter). The decoder therefore decodes `coincidence-unit-mix`.

use std::fs;

use serde::Deserialize;
use serde_json::value::RawValue;

use timetravel_contract::fixtures::{RawInputCase, parse_operation_example, parse_raw_input_case};
use timetravel_contract::{
    Answer, AnswerOutcome, AnyRequest, Assign, CoincidenceRequest, CoincidenceResult,
    ContractError, ContractVersion, CoordinateInput, CountRequest, CountResult, CycleLengthInput,
    ErrorCode, ExactText, Fraction, FractionInput, InstantInput, LATEST_VERSION, MusicalCoordinate,
    Operation, PhasePoint, PhaseRequest, PhaseResult, SUPPORTED_VERSIONS, SignedExactText,
    SignedFractionInput, UnavailableSpan, UnphaseItem, UnphaseRequest, UnphaseResult, WholeNumber,
    WindowBounds, WindowRequest, WindowResult, WindowSpec, decode_answer, decode_any_request,
    decode_request, encode_answer, encode_answer_outcome, encode_error, limits,
};

const TIMELINE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
const ABOVE_BOUND: &str = "170141183460469231731687303715884105728";
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures");

const TEN_NAMES: &str = "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count.";
const FIVE_NAMES: &str = "Operation must be one of grid, resolve, reexpress, locate or offset.";
const THREE_NAMES: &str = "Operation must be one of grid, resolve or reexpress.";
const ONE_FORM: &str =
    "must use one form: a coordinate, a frame with an optional remainder, or seconds.";

const WINDOW: &str = r#"{"firstFrame":"0","endFrameExclusive":"4800"}"#;
const BARS: &str = r#"{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"}"#;
const ORIGIN: &str =
    r#"{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}"#;
const SECONDS: &str = r#"{"seconds":{"numerator":"3","denominator":"2"}}"#;

// ---------------------------------------------------------------------------
// Builders and readers
// ---------------------------------------------------------------------------

fn window_doc(operation: &str, window: &str, extra: &str) -> String {
    format!(r#"{{"version":"0.4","operation":"{operation}",{TIMELINE},"window":{window}{extra}}}"#)
}

fn phase_doc(cycle: &str, anchor: &str, points: &str) -> String {
    format!(
        r#"{{"version":"0.4","operation":"phase",{TIMELINE},"cycleLength":{cycle}{anchor},"points":[{points}]}}"#
    )
}

fn unphase_doc(cycle: &str, anchor: &str, items: &str, tail: &str) -> String {
    format!(
        r#"{{"version":"0.4","operation":"unphase",{TIMELINE},"cycleLength":{cycle}{anchor},"items":[{items}]{tail}}}"#
    )
}

fn coincidence_doc(cycles: &str, tail: &str) -> String {
    format!(
        r#"{{"version":"0.4","operation":"coincidence",{TIMELINE},"cycleLengths":[{cycles}]{tail}}}"#
    )
}

fn grid_doc(version: &str, operation: &str) -> String {
    format!(
        r#"{{"version":"{version}"{operation},{TIMELINE},"startBar":1,"barCount":1,"divisions":[5,6]}}"#
    )
}

fn fr(numerator: &str, denominator: &str) -> String {
    format!(r#"{{"numerator":"{numerator}","denominator":"{denominator}"}}"#)
}

fn item(cycle: &str, numerator: &str, denominator: &str) -> String {
    format!(
        r#"{{"cycle":"{cycle}","phase":{}}}"#,
        fr(numerator, denominator)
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

/// The error document of an `invalid-field` fault of a 0.4 request.
fn invalid(field: &str, rule: &str, message: &str) -> String {
    format!(
        r#"{{"kind":"error","version":"0.4","code":"invalid-field","field":"{field}","rule":"{rule}","message":"{message}"}}"#
    )
}

fn unknown_field(operation: &str, path: &str) -> String {
    invalid(
        path,
        "unknown-field",
        &format!("The request has a field the {operation} operation does not define: {path}."),
    )
}

fn window_of(text: &str) -> WindowRequest {
    match decode_any_request(text.as_bytes()) {
        Ok(AnyRequest::Window(request)) => request,
        other => panic!("expected a window request, got {other:?}"),
    }
}

fn count_of(text: &str) -> CountRequest {
    match decode_any_request(text.as_bytes()) {
        Ok(AnyRequest::Count(request)) => request,
        other => panic!("expected a count request, got {other:?}"),
    }
}

fn phase_of(text: &str) -> PhaseRequest {
    match decode_any_request(text.as_bytes()) {
        Ok(AnyRequest::Phase(request)) => request,
        other => panic!("expected a phase request, got {other:?}"),
    }
}

fn unphase_of(text: &str) -> UnphaseRequest {
    match decode_any_request(text.as_bytes()) {
        Ok(AnyRequest::Unphase(request)) => request,
        other => panic!("expected an unphase request, got {other:?}"),
    }
}

fn coincidence_of(text: &str) -> CoincidenceRequest {
    match decode_any_request(text.as_bytes()) {
        Ok(AnyRequest::Coincidence(request)) => request,
        other => panic!("expected a coincidence request, got {other:?}"),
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

fn cycle_length(numerator: &str, denominator: &str, unit: &str) -> CycleLengthInput {
    CycleLengthInput {
        amount: fraction_input(numerator, denominator),
        unit: unit.to_owned(),
    }
}

// ---------------------------------------------------------------------------
// The version gate on the operation (step 3b)
// ---------------------------------------------------------------------------

#[test]
fn the_supported_set_ends_at_0_8_and_0_1_stays_the_error_version() {
    assert_eq!(
        SUPPORTED_VERSIONS.as_slice(),
        ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]
    );
    assert_eq!(LATEST_VERSION, "0.8");
    assert_eq!(ContractVersion::latest().as_str(), "0.8");
    assert_eq!(timetravel_contract::CURRENT_VERSION, "0.1");
    assert!(ContractVersion::parse("0.4").is_some_and(|version| version.is_supported()));
    assert!(ContractVersion::parse("0.5").is_some_and(|version| version.is_supported()));
    assert!(ContractVersion::parse("0.9").is_some_and(|version| !version.is_supported()));
}

#[test]
fn a_0_4_request_names_each_of_the_ten_operations() {
    let documents = [
        (grid_doc("0.4", ""), Operation::Grid),
        (grid_doc("0.4", r#","operation":"grid""#), Operation::Grid),
        (window_doc("window", WINDOW, ""), Operation::Window),
        (window_doc("count", WINDOW, ""), Operation::Count),
        (phase_doc(BARS, "", ""), Operation::Phase),
        (unphase_doc(BARS, "", "", ""), Operation::Unphase),
        (coincidence_doc(BARS, ""), Operation::Coincidence),
        (
            format!(r#"{{"version":"0.4","operation":"resolve",{TIMELINE},"points":[]}}"#),
            Operation::Resolve,
        ),
        (
            format!(
                r#"{{"version":"0.4","operation":"reexpress",{TIMELINE},"points":[],"sampleRates":[44100]}}"#
            ),
            Operation::Reexpress,
        ),
        (
            format!(r#"{{"version":"0.4","operation":"locate",{TIMELINE},"times":[]}}"#),
            Operation::Locate,
        ),
        (
            format!(r#"{{"version":"0.4","operation":"offset",{TIMELINE},"items":[]}}"#),
            Operation::Offset,
        ),
    ];
    for (text, operation) in documents {
        let request =
            decode_any_request(text.as_bytes()).unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(request.operation(), operation, "{text}");
        assert_eq!(request.version().as_str(), "0.4", "{text}");
    }
    // The grid-only entry still reads a 0.4 grid request.
    assert!(decode_request(grid_doc("0.4", "").as_bytes()).is_ok());
}

#[test]
fn the_ten_operation_names_are_written_and_read_in_the_contracts_order() {
    let names: Vec<&str> = Operation::ALL
        .iter()
        .map(|operation| operation.as_str())
        .collect();
    assert_eq!(
        names,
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
    for (name, operation) in [
        ("phase", Operation::Phase),
        ("unphase", Operation::Unphase),
        ("coincidence", Operation::Coincidence),
        ("window", Operation::Window),
        ("count", Operation::Count),
    ] {
        assert_eq!(Operation::from_name(name), Some(operation));
        assert_eq!(operation.as_str(), name);
    }
}

#[test]
fn a_0_4_request_naming_any_other_operation_is_allowed_value_with_the_ten_name_message() {
    let expected = invalid("operation", "allowed-value", TEN_NAMES);
    for value in ["ramp", "Window", "count ", "", "quantize", "Phase"] {
        // Step 3b comes before the unknown-field check, wherever `operation` sits
        // in the document, and before any shape check.
        let documents = [
            grid_doc("0.4", &format!(r#","operation":"{value}""#)),
            format!(r#"{{"version":"0.4",{TIMELINE},"operation":"{value}"}}"#),
            format!(r#"{{"version":"0.4","operation":"{value}","bogus":1,{TIMELINE}}}"#),
            window_doc(value, WINDOW, ""),
        ];
        for text in documents {
            assert_eq!(error_text(&text), expected, "{value:?}: {text}");
        }
    }
    // The grid-only entry names the same set for a 0.4 request.
    let error = decode_request(grid_doc("0.4", r#","operation":"ramp""#).as_bytes())
        .expect_err("not an operation of 0.4");
    assert_eq!(encode_error(&error), expected);
    // The grid-only entry refuses a new operation of a 0.4 request the same way.
    let error = decode_request(window_doc("window", WINDOW, "").as_bytes())
        .expect_err("the grid-only entry reads grid requests only");
    assert_eq!(encode_error(&error), expected);
    // Not a string, `null` included: wrong-type, at the request's version.
    for (value, sent) in [("1", "a number"), ("null", "nothing"), ("[]", "a list")] {
        assert_eq!(
            error_text(&grid_doc("0.4", &format!(r#","operation":{value}"#))),
            invalid(
                "operation",
                "wrong-type",
                &format!("Operation must be text, not {sent}.")
            ),
            "{value}"
        );
    }
}

#[test]
fn an_earlier_version_naming_a_new_operation_keeps_its_own_error_with_or_without_its_fields() {
    let own_fields = [
        ("window", format!(r#""window":{WINDOW},"divisions":[5,6]"#)),
        ("count", format!(r#""window":{WINDOW}"#)),
        ("phase", format!(r#""cycleLength":{BARS},"points":[]"#)),
        ("unphase", format!(r#""cycleLength":{BARS},"items":[]"#)),
        ("coincidence", format!(r#""cycleLengths":[{BARS}]"#)),
    ];
    for (version, names) in [("0.3", FIVE_NAMES), ("0.2", THREE_NAMES)] {
        let expected = format!(
            r#"{{"kind":"error","version":"{version}","code":"invalid-field","field":"operation","rule":"allowed-value","message":"{names}"}}"#
        );
        for (name, fields) in &own_fields {
            let documents = [
                format!(r#"{{"version":"{version}","operation":"{name}",{TIMELINE}}}"#),
                format!(r#"{{"version":"{version}","operation":"{name}",{TIMELINE},{fields}}}"#),
                format!(r#"{{"version":"{version}",{fields},{TIMELINE},"operation":"{name}"}}"#),
                grid_doc(version, &format!(r#","operation":"{name}""#)),
                format!(r#"{{"version":"{version}","operation":"{name}","bogus":1}}"#),
            ];
            for text in documents {
                assert_eq!(error_text(&text), expected, "{text}");
            }
        }
    }
    // A 0.1 request that names any operation is still an unknown field.
    let expected = r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"unknown-field","message":"The request has a field this version does not define: operation."}"#;
    for (name, fields) in &own_fields {
        let documents = [
            grid_doc("0.1", &format!(r#","operation":"{name}""#)),
            format!(r#"{{"version":"0.1","operation":"{name}",{TIMELINE},{fields}}}"#),
        ];
        for text in documents {
            assert_eq!(error_text(&text), expected, "{text}");
        }
    }
}

#[test]
fn a_0_4_request_of_an_older_operation_is_the_0_3_request_with_the_new_version() {
    let documents = [
        grid_doc("0.3", ""),
        grid_doc("0.3", r#","operation":"grid""#),
        format!(
            r#"{{"version":"0.3","operation":"resolve",{TIMELINE},"points":[{ORIGIN_COORD}],"divisions":[5]}}"#,
            ORIGIN_COORD = r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}"#
        ),
        format!(
            r#"{{"version":"0.3","operation":"reexpress",{TIMELINE},"points":[{{"frame":"0"}}],"sampleRates":[44100]}}"#
        ),
        format!(
            r#"{{"version":"0.3","operation":"locate",{TIMELINE},"times":[{{"frame":"7"}},{{"seconds":{}}}],"divisions":[5],"frameRounding":"nearest"}}"#,
            fr("2", "14")
        ),
        format!(
            r#"{{"version":"0.3","operation":"offset",{TIMELINE},"items":[{{"from":{{"bar":1,"span":1,"fraction":{}}},"by":{{"amount":{{"numerator":"-1","denominator":"2"}},"unit":"bars"}}}}]}}"#,
            fr("0", "1")
        ),
    ];
    let with_version = |request: AnyRequest| -> AnyRequest {
        let four = ContractVersion::parse("0.4").expect("0.4");
        match request {
            AnyRequest::Grid(r) => {
                AnyRequest::Grid(timetravel_contract::GridRequest { version: four, ..r })
            }
            AnyRequest::Resolve(r) => {
                AnyRequest::Resolve(timetravel_contract::ResolveRequest { version: four, ..r })
            }
            AnyRequest::Reexpress(r) => {
                AnyRequest::Reexpress(timetravel_contract::ReexpressRequest { version: four, ..r })
            }
            AnyRequest::Locate(r) => {
                AnyRequest::Locate(timetravel_contract::LocateRequest { version: four, ..r })
            }
            AnyRequest::Offset(r) => {
                AnyRequest::Offset(timetravel_contract::OffsetRequest { version: four, ..r })
            }
            other => panic!("not a 0.3 request: {other:?}"),
        }
    };
    for text in documents {
        let old = decode_any_request(text.as_bytes()).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        let renamed = text.replacen(r#""version":"0.3""#, r#""version":"0.4""#, 1);
        let new =
            decode_any_request(renamed.as_bytes()).unwrap_or_else(|e| panic!("{renamed}: {e:?}"));
        assert_eq!(with_version(old), new, "{text}");
    }
}

#[test]
fn every_unsupported_version_lists_the_eight_versions_and_0_8_is_no_longer_unsupported() {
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
            format!(r#"{{"version":"{requested}","operation":"window","bogus":1}}"#);
        assert_eq!(
            error_of(&with_operation).code,
            ErrorCode::UnsupportedVersion
        );
    }
    // An error found after the version is identified carries it (D2), so a 0.4
    // error says 0.4; one found before says 0.1.
    assert_eq!(error_of(&grid_doc("0.4", r#","bogus":1"#)).version, "0.4");
    assert_eq!(
        error_of(&window_doc("window", WINDOW, r#","bogus":1"#)).version,
        "0.4"
    );
    assert_eq!(error_of(r#"{"version":"0.9"}"#).version, "0.1");
    assert_eq!(
        error_of(r#"{"version":"0.4","operation":"window","window":"#).version,
        "0.1",
        "not JSON: found before any version is identified"
    );
}

// ---------------------------------------------------------------------------
// window and count: the request shape
// ---------------------------------------------------------------------------

#[test]
fn window_decodes_every_field_and_keeps_the_values_as_supplied() {
    let text = window_doc(
        "window",
        r#"{"firstFrame":"3600","endFrameExclusive":"4800"}"#,
        r#","divisions":[5,6,5],"assign":"nearest-frame","frameRounding":"nearest""#,
    );
    let request = window_of(&text);
    assert_eq!(request.version.as_str(), "0.4");
    assert_eq!(request.tempo.value, "120");
    assert_eq!(request.meter.numerator, whole(4));
    assert_eq!(request.beat_grouping.len(), 4);
    assert_eq!(request.sample_rate, whole(48_000));
    assert_eq!(
        request.window,
        WindowSpec {
            first_frame: signed_exact("3600"),
            end_frame_exclusive: signed_exact("4800"),
        }
    );
    assert_eq!(request.divisions.len(), 3, "as supplied, with the repeat");
    assert_eq!(request.assign.as_deref(), Some("nearest-frame"));
    assert_eq!(request.frame_rounding.as_deref(), Some("nearest"));
}

#[test]
fn window_and_count_default_when_the_optional_fields_are_omitted() {
    let request = window_of(&window_doc("window", WINDOW, ""));
    assert!(request.divisions.is_empty());
    assert_eq!(request.assign, None);
    assert_eq!(request.frame_rounding, None);
    let request = count_of(&window_doc("count", WINDOW, ""));
    assert!(request.divisions.is_empty());
    assert_eq!(request.assign, None);
}

#[test]
fn count_decodes_like_window_without_frame_rounding() {
    let text = window_doc(
        "count",
        r#"{"firstFrame":"0","endFrameExclusive":"480096000"}"#,
        r#","divisions":[5,6],"assign":"time""#,
    );
    let request = count_of(&text);
    assert_eq!(request.version.as_str(), "0.4");
    assert_eq!(request.sample_rate, whole(48_000));
    assert_eq!(
        request.window.end_frame_exclusive,
        signed_exact("480096000")
    );
    assert_eq!(request.divisions.len(), 2);
    assert_eq!(request.assign.as_deref(), Some("time"));
    // `frameRounding` is a field of `window` only.
    let text = window_doc("count", WINDOW, r#","frameRounding":"nearest""#);
    assert_eq!(
        error_text(&text),
        unknown_field("count", "frameRounding"),
        "count takes no frameRounding"
    );
}

#[test]
fn assign_names_are_read_and_written_back() {
    assert_eq!(Assign::Time.as_str(), "time");
    assert_eq!(Assign::NearestFrame.as_str(), "nearest-frame");
    assert_eq!(Assign::from_name("time"), Some(Assign::Time));
    assert_eq!(
        Assign::from_name("nearest-frame"),
        Some(Assign::NearestFrame)
    );
    for bad in ["floor", "Time", "nearest", "", "time ", "nearest-frame "] {
        assert_eq!(Assign::from_name(bad), None, "{bad:?}");
    }
    assert_eq!(Assign::ALL.len(), 2);
}

#[test]
fn window_requires_the_window_and_both_frames_in_order() {
    let without_window =
        format!(r#"{{"version":"0.4","operation":"window",{TIMELINE},"divisions":[5]}}"#);
    assert_eq!(
        error_text(&without_window),
        invalid("window", "required", "The request has no window.")
    );
    assert_eq!(
        error_text(&window_doc("count", r#"{"endFrameExclusive":"1"}"#, "")),
        invalid(
            "window.firstFrame",
            "required",
            "The request has no window.firstFrame."
        )
    );
    assert_eq!(
        error_text(&window_doc("window", r#"{"firstFrame":"1"}"#, "")),
        invalid(
            "window.endFrameExclusive",
            "required",
            "The request has no window.endFrameExclusive."
        )
    );
    // The first frame is read before the end.
    assert_eq!(
        field_of(&window_doc("window", "{}", "")),
        "window.firstFrame"
    );
    // A window that is not an object is wrong-type.
    assert_eq!(
        error_text(&window_doc("window", "[]", "")),
        invalid(
            "window",
            "wrong-type",
            "Window must be an object, not a list."
        )
    );
}

fn field_of(text: &str) -> String {
    error_of(text).field.clone().expect("an error with a field")
}

#[test]
fn window_frames_are_canonical_decimal_text() {
    for bad in ["-3", "+1", "01", "3.5", "", " 3", "-0", "0x10"] {
        let text = window_doc(
            "window",
            &format!(r#"{{"firstFrame":"{bad}","endFrameExclusive":"4800"}}"#),
            "",
        );
        assert_eq!(
            error_text(&text),
            invalid(
                "window.firstFrame",
                "decimal-text",
                "Window first frame must be written as digits with no sign and no leading zeros, such as 3 or 0."
            ),
            "{bad:?}"
        );
        let text = window_doc(
            "count",
            &format!(r#"{{"firstFrame":"0","endFrameExclusive":"{bad}"}}"#),
            "",
        );
        assert_eq!(
            error_text(&text),
            invalid(
                "window.endFrameExclusive",
                "decimal-text",
                "Window end frame must be written as digits with no sign and no leading zeros, such as 3 or 0."
            ),
            "{bad:?}"
        );
    }
    // Not text at all: wrong-type, with the entry's label.
    let text = window_doc(
        "window",
        r#"{"firstFrame":0,"endFrameExclusive":"4800"}"#,
        "",
    );
    assert_eq!(
        error_text(&text),
        invalid(
            "window.firstFrame",
            "wrong-type",
            "Window first frame must be text, not a number."
        )
    );
    // The two forms of zero and a large value are canonical.
    assert!(
        decode_any_request(
            window_doc(
                "window",
                &format!(r#"{{"firstFrame":"0","endFrameExclusive":"{ABOVE_BOUND}"}}"#),
                ""
            )
            .as_bytes()
        )
        .is_ok()
    );
}

#[test]
fn the_decoder_keeps_the_window_values_the_engine_judges() {
    // An end before the first frame, an end beyond the endpoint, an unknown
    // `assign` word, an unknown `frameRounding`, 65 divisions and a negative
    // division are all step 6 and 7 checks: they decode.
    let request = window_of(&window_doc(
        "window",
        r#"{"firstFrame":"4800","endFrameExclusive":"4000"}"#,
        "",
    ));
    assert_eq!(request.window.first_frame, signed_exact("4800"));
    assert_eq!(request.window.end_frame_exclusive, signed_exact("4000"));
    let request = window_of(&window_doc(
        "window",
        &format!(r#"{{"firstFrame":"0","endFrameExclusive":"{ABOVE_BOUND}"}}"#),
        "",
    ));
    assert_eq!(
        request.window.end_frame_exclusive,
        signed_exact(ABOVE_BOUND)
    );
    let request = window_of(&window_doc(
        "window",
        WINDOW,
        r#","assign":"floor","frameRounding":"bogus","divisions":[-3,0]"#,
    ));
    assert_eq!(request.assign.as_deref(), Some("floor"));
    assert_eq!(request.frame_rounding.as_deref(), Some("bogus"));
    assert_eq!(request.divisions.len(), 2);
    let many = vec!["5"; 65].join(",");
    let request = count_of(&window_doc(
        "count",
        WINDOW,
        &format!(r#","divisions":[{many}]"#),
    ));
    assert_eq!(request.divisions.len(), 65);
}

#[test]
fn window_checks_the_shapes_in_the_field_tables_order() {
    // window, then divisions, then assign, then frameRounding (contract 2.8).
    let bad_window = r#"{"firstFrame":"-1","endFrameExclusive":"4800"}"#;
    assert_eq!(
        field_of(&window_doc(
            "window",
            bad_window,
            r#","divisions":["x"],"assign":1,"frameRounding":1"#
        )),
        "window.firstFrame"
    );
    assert_eq!(
        field_of(&window_doc(
            "window",
            WINDOW,
            r#","frameRounding":1,"assign":1,"divisions":["x"]"#
        )),
        "divisions[0]"
    );
    assert_eq!(
        error_text(&window_doc(
            "window",
            WINDOW,
            r#","frameRounding":1,"assign":1"#
        )),
        invalid("assign", "wrong-type", "Assign must be text, not a number.")
    );
    assert_eq!(
        field_of(&window_doc("window", WINDOW, r#","frameRounding":1"#)),
        "frameRounding"
    );
    // The timeline fields come first, as in every operation.
    let bad_tempo = format!(
        r#"{{"version":"0.4","operation":"window","tempo":1,"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1],"sampleRate":48000,"window":{bad_window}}}"#
    );
    assert_eq!(field_of(&bad_tempo), "tempo");
}

#[test]
fn window_and_count_unknown_fields_name_the_operation_and_come_before_the_shapes() {
    for (operation, field) in [
        ("window", "startBar"),
        ("window", "barCount"),
        ("window", "points"),
        ("window", "times"),
        ("count", "items"),
        ("count", "bogus"),
    ] {
        let text = window_doc(operation, WINDOW, &format!(r#","{field}":1"#));
        assert_eq!(error_text(&text), unknown_field(operation, field));
    }
    // A nested unknown field is at its own path.
    assert_eq!(
        error_text(&window_doc(
            "window",
            r#"{"firstFrame":"0","endFrameExclusive":"1","last":"2"}"#,
            ""
        )),
        unknown_field("window", "window.last")
    );
    // The order: the root, then tempo and meter, then `window`.
    let text = format!(
        r#"{{"version":"0.4","operation":"count","tempo":{{"value":"120","note":"quarter","x":1}},{rest},"window":{{"firstFrame":"0","endFrameExclusive":"1","y":1}}}}"#,
        rest = r#""meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#
    );
    assert_eq!(field_of(&text), "tempo.x");
    // Unknown fields come before shape faults.
    assert_eq!(
        field_of(&window_doc(
            "window",
            r#"{"firstFrame":"-1","endFrameExclusive":"1","y":1}"#,
            ""
        )),
        "window.y"
    );
}

// ---------------------------------------------------------------------------
// The instant (anchor and points)
// ---------------------------------------------------------------------------

#[test]
fn an_instant_is_a_coordinate_a_frame_with_an_optional_remainder_or_seconds() {
    let points = [
        ORIGIN.to_owned(),
        r#"{"frame":"4800"}"#.to_owned(),
        format!(r#"{{"frame":"4800","remainder":{}}}"#, fr("2", "14")),
        SECONDS.to_owned(),
    ]
    .join(",");
    let request = phase_of(&phase_doc(BARS, "", &points));
    assert_eq!(request.points.len(), 4);
    assert_eq!(
        request.points.first(),
        Some(&InstantInput::Coordinate(CoordinateInput {
            bar: whole(1),
            span: whole(1),
            fraction: fraction_input("0", "1"),
        }))
    );
    assert_eq!(
        request.points.get(1),
        Some(&InstantInput::Frame {
            frame: signed_exact("4800"),
            remainder: None
        })
    );
    // The remainder keeps its terms as written.
    assert_eq!(
        request.points.get(2),
        Some(&InstantInput::Frame {
            frame: signed_exact("4800"),
            remainder: Some(fraction_input("2", "14")),
        })
    );
    assert_eq!(
        request.points.get(3),
        Some(&InstantInput::Seconds(signed_fraction_input("3", "2")))
    );
}

#[test]
fn the_anchor_is_an_instant_and_is_none_when_omitted() {
    assert_eq!(phase_of(&phase_doc(BARS, "", "")).anchor, None);
    let anchor = format!(r#","anchor":{{"frame":"10","remainder":{}}}"#, fr("1", "2"));
    let request = phase_of(&phase_doc(BARS, &anchor, ""));
    assert_eq!(
        request.anchor,
        Some(InstantInput::Frame {
            frame: signed_exact("10"),
            remainder: Some(fraction_input("1", "2")),
        })
    );
    let anchor = format!(r#","anchor":{SECONDS}"#);
    assert_eq!(
        unphase_of(&unphase_doc(BARS, &anchor, "", "")).anchor,
        Some(InstantInput::Seconds(signed_fraction_input("3", "2")))
    );
    let anchor = format!(r#","anchor":{ORIGIN}"#);
    assert!(matches!(
        coincidence_of(&coincidence_doc(BARS, &anchor)).anchor,
        Some(InstantInput::Coordinate(_))
    ));
}

#[test]
fn an_instant_with_no_form_or_more_than_one_is_item_form_at_its_path() {
    let coordinate =
        r#""coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}"#;
    let remainder = format!(r#""remainder":{}"#, fr("1", "2"));
    let seconds = r#""seconds":{"numerator":"3","denominator":"2"}"#;
    let bad = [
        "{}".to_owned(),
        format!("{{{coordinate},\"frame\":\"0\"}}"),
        format!("{{\"frame\":\"0\",{seconds}}}"),
        format!("{{{coordinate},{seconds}}}"),
        format!("{{{remainder}}}"),
        format!("{{{remainder},{seconds}}}"),
        format!("{{{coordinate},{remainder}}}"),
    ];
    for instant in &bad {
        let points = format!("{ORIGIN},{instant}");
        assert_eq!(
            error_text(&phase_doc(BARS, "", &points)),
            invalid("points[1]", "item-form", &format!("Points[1] {ONE_FORM}")),
            "{instant}"
        );
        assert_eq!(
            error_text(&phase_doc(BARS, &format!(r#","anchor":{instant}"#), "")),
            invalid("anchor", "item-form", &format!("Anchor {ONE_FORM}")),
            "{instant}"
        );
    }
    // `unphase` and `coincidence` read the anchor the same way.
    let anchor = format!(r#","anchor":{}"#, bad.first().expect("a case"));
    for text in [
        unphase_doc(BARS, &anchor, "", ""),
        coincidence_doc(BARS, &anchor),
    ] {
        assert_eq!(field_of(&text), "anchor");
    }
    // `reexpress` keeps its own wording for its own points.
    let reexpress = format!(
        r#"{{"version":"0.4","operation":"reexpress",{TIMELINE},"points":[{{}}],"sampleRates":[44100]}}"#
    );
    assert_eq!(
        error_text(&reexpress),
        invalid(
            "points[0]",
            "item-form",
            "Points[0] must have exactly one of coordinate and frame."
        )
    );
}

#[test]
fn the_form_of_an_instant_is_judged_before_its_parts() {
    let points = format!(r#"{{"frame":"-1","seconds":{}}}"#, fr("1", "1"));
    assert_eq!(
        field_of(&phase_doc(BARS, "", &points)),
        "points[0]",
        "item-form first"
    );
}

#[test]
fn the_parts_of_an_instant_are_checked_at_their_own_paths() {
    let cases = [
        (
            r#"{"frame":"-1"}"#.to_owned(),
            "points[0].frame",
            "decimal-text",
            "Points[0] frame must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
        (
            r#"{"frame":"1","remainder":{"numerator":"+1","denominator":"2"}}"#.to_owned(),
            "points[0].remainder.numerator",
            "decimal-text",
            "Points[0] remainder numerator must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
        (
            r#"{"seconds":{"numerator":"1"}}"#.to_owned(),
            "points[0].seconds.denominator",
            "required",
            "The request has no points[0].seconds.denominator.",
        ),
        (
            r#"{"seconds":{"numerator":"-1","denominator":"2"}}"#.to_owned(),
            "points[0].seconds.numerator",
            "decimal-text",
            "Points[0] seconds numerator must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
        (
            r#"{"coordinate":{"bar":1.5,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}"#
                .to_owned(),
            "points[0].coordinate.bar",
            "whole-number",
            "Points[0] coordinate bar must be written as a whole number, such as 48000.",
        ),
        (
            r#"{"coordinate":{"bar":1,"span":1}}"#.to_owned(),
            "points[0].coordinate.fraction",
            "required",
            "The request has no points[0].coordinate.fraction.",
        ),
        (
            "5".to_owned(),
            "points[0]",
            "wrong-type",
            "Points[0] must be an object, not a number.",
        ),
    ];
    for (instant, field, rule, message) in cases {
        assert_eq!(
            error_text(&phase_doc(BARS, "", &instant)),
            invalid(field, rule, message),
            "{instant}"
        );
    }
    // The anchor's parts have their own paths and labels.
    let anchor = r#","anchor":{"frame":"01"}"#;
    assert_eq!(
        error_text(&phase_doc(BARS, anchor, "")),
        invalid(
            "anchor.frame",
            "decimal-text",
            "Anchor frame must be written as digits with no sign and no leading zeros, such as 3 or 0."
        )
    );
    let anchor = r#","anchor":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"-1"}}}"#;
    assert_eq!(
        field_of(&phase_doc(BARS, anchor, "")),
        "anchor.coordinate.fraction.denominator"
    );
}

#[test]
fn the_decoder_keeps_the_instant_values_the_engine_judges() {
    // A bar beyond 1,010,000, a span beyond the meter, a zero denominator, a
    // remainder not below 1 and a component beyond 2^127 - 1 are value checks.
    let points = [
        r#"{"coordinate":{"bar":1010001,"span":9,"fraction":{"numerator":"5","denominator":"0"}}}"#
            .to_owned(),
        format!(
            r#"{{"frame":"{ABOVE_BOUND}","remainder":{}}}"#,
            fr("3", "2")
        ),
        format!(r#"{{"seconds":{{"numerator":"{ABOVE_BOUND}","denominator":"1"}}}}"#),
    ]
    .join(",");
    let request = phase_of(&phase_doc(BARS, "", &points));
    assert_eq!(request.points.len(), 3);
    assert_eq!(
        request.points.get(1),
        Some(&InstantInput::Frame {
            frame: signed_exact(ABOVE_BOUND),
            remainder: Some(fraction_input("3", "2")),
        })
    );
}

#[test]
fn an_instant_checks_unknown_fields_at_every_depth() {
    let cases = [
        (
            phase_doc(BARS, "", r#"{"frame":"0","bogus":1}"#),
            "points[0].bogus",
        ),
        (
            phase_doc(
                BARS,
                "",
                r#"{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1","z":1}}}"#,
            ),
            "points[0].coordinate.fraction.z",
        ),
        (
            phase_doc(
                BARS,
                "",
                r#"{"frame":"1","remainder":{"numerator":"0","denominator":"1","z":1}}"#,
            ),
            "points[0].remainder.z",
        ),
        (
            phase_doc(
                BARS,
                "",
                r#"{"seconds":{"numerator":"0","denominator":"1","z":1}}"#,
            ),
            "points[0].seconds.z",
        ),
        (
            phase_doc(BARS, r#","anchor":{"frame":"0","bogus":1}"#, ""),
            "anchor.bogus",
        ),
        (
            phase_doc(
                BARS,
                r#","anchor":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"},"z":1}}"#,
                "",
            ),
            "anchor.coordinate.z",
        ),
    ];
    for (text, path) in cases {
        assert_eq!(error_text(&text), unknown_field("phase", path), "{path}");
    }
}

// ---------------------------------------------------------------------------
// The cycle length
// ---------------------------------------------------------------------------

#[test]
fn a_cycle_length_keeps_any_fraction_terms_and_the_unit_as_written() {
    let cycle = r#"{"amount":{"numerator":"2","denominator":"14"},"unit":"spans"}"#;
    let request = phase_of(&phase_doc(cycle, "", ""));
    assert_eq!(request.cycle_length, cycle_length("2", "14", "spans"));
    // Whether the unit is one of the five, and whether the amount is above zero,
    // are value checks: a text unit and a zero amount decode.
    let cycle = r#"{"amount":{"numerator":"0","denominator":"0"},"unit":"beats"}"#;
    let request = unphase_of(&unphase_doc(cycle, "", "", ""));
    assert_eq!(request.cycle_length, cycle_length("0", "0", "beats"));
    let cycles = [
        r#"{"amount":{"numerator":"1","denominator":"3"},"unit":"bars"}"#,
        r#"{"amount":{"numerator":"1","denominator":"4"},"unit":"seconds"}"#,
    ]
    .join(",");
    let request = coincidence_of(&coincidence_doc(&cycles, ""));
    assert_eq!(
        request.cycle_lengths,
        [
            cycle_length("1", "3", "bars"),
            cycle_length("1", "4", "seconds")
        ]
    );
}

#[test]
fn a_cycle_length_amount_is_unsigned_canonical_text() {
    for (path, cycle) in [
        (
            "cycleLength.amount.numerator",
            r#"{"amount":{"numerator":"-1","denominator":"1"},"unit":"bars"}"#,
        ),
        (
            "cycleLength.amount.numerator",
            r#"{"amount":{"numerator":"+1","denominator":"1"},"unit":"bars"}"#,
        ),
        (
            "cycleLength.amount.denominator",
            r#"{"amount":{"numerator":"1","denominator":"01"},"unit":"bars"}"#,
        ),
    ] {
        let label = path.replace("cycleLength.amount.", "Cycle length amount ");
        assert_eq!(
            error_text(&phase_doc(cycle, "", "")),
            invalid(
                path,
                "decimal-text",
                &format!(
                    "{label} must be written as digits with no sign and no leading zeros, such as 3 or 0."
                )
            )
        );
    }
    // In `coincidence` the path carries the entry's index.
    let cycles =
        format!(r#"{BARS},{{"amount":{{"numerator":"-1","denominator":"1"}},"unit":"bars"}}"#);
    assert_eq!(
        error_text(&coincidence_doc(&cycles, "")),
        invalid(
            "cycleLengths[1].amount.numerator",
            "decimal-text",
            "Cycle lengths[1] amount numerator must be written as digits with no sign and no leading zeros, such as 3 or 0."
        )
    );
}

#[test]
fn a_cycle_length_requires_both_fields_and_checks_the_amount_before_the_unit() {
    assert_eq!(
        error_text(&phase_doc(r#"{"unit":"bars"}"#, "", "")),
        invalid(
            "cycleLength.amount",
            "required",
            "The request has no cycleLength.amount."
        )
    );
    assert_eq!(
        error_text(&phase_doc(
            r#"{"amount":{"numerator":"1","denominator":"1"}}"#,
            "",
            ""
        )),
        invalid(
            "cycleLength.unit",
            "required",
            "The request has no cycleLength.unit."
        )
    );
    assert_eq!(
        error_text(&phase_doc(
            r#"{"amount":{"numerator":"1","denominator":"1"},"unit":3}"#,
            "",
            ""
        )),
        invalid(
            "cycleLength.unit",
            "wrong-type",
            "Cycle length unit must be text, not a number."
        )
    );
    // The amount (numerator, then denominator) comes before the unit.
    assert_eq!(
        field_of(&phase_doc(
            r#"{"amount":{"numerator":"-1","denominator":"-1"},"unit":3}"#,
            "",
            ""
        )),
        "cycleLength.amount.numerator"
    );
    assert_eq!(
        field_of(&phase_doc(
            r#"{"amount":{"numerator":"1","denominator":"-1"},"unit":3}"#,
            "",
            ""
        )),
        "cycleLength.amount.denominator"
    );
    // A cycle length that is not an object.
    assert_eq!(
        error_text(&phase_doc("[]", "", "")),
        invalid(
            "cycleLength",
            "wrong-type",
            "Cycle length must be an object, not a list."
        )
    );
}

// ---------------------------------------------------------------------------
// phase
// ---------------------------------------------------------------------------

#[test]
fn phase_decodes_the_cycle_length_the_anchor_and_every_point_as_supplied() {
    let points = format!("{ORIGIN},{ORIGIN},{SECONDS}");
    let request = phase_of(&phase_doc(BARS, "", &points));
    assert_eq!(request.version.as_str(), "0.4");
    assert_eq!(request.sample_rate, whole(48_000));
    assert_eq!(request.cycle_length, cycle_length("1", "1", "bars"));
    assert_eq!(request.points.len(), 3, "repeats are kept");
    // An empty `points` is a valid request; so is a very long one (a step 6 count).
    assert!(phase_of(&phase_doc(BARS, "", "")).points.is_empty());
    let many = vec![ORIGIN; 10_001].join(",");
    assert_eq!(phase_of(&phase_doc(BARS, "", &many)).points.len(), 10_001);
}

#[test]
fn phase_requires_the_cycle_length_and_the_points_in_that_order() {
    let neither = format!(r#"{{"version":"0.4","operation":"phase",{TIMELINE}}}"#);
    assert_eq!(
        error_text(&neither),
        invalid("cycleLength", "required", "The request has no cycleLength.")
    );
    let no_points =
        format!(r#"{{"version":"0.4","operation":"phase",{TIMELINE},"cycleLength":{BARS}}}"#);
    assert_eq!(
        error_text(&no_points),
        invalid("points", "required", "The request has no points.")
    );
    let not_a_list = format!(
        r#"{{"version":"0.4","operation":"phase",{TIMELINE},"cycleLength":{BARS},"points":{{}}}}"#
    );
    assert_eq!(
        error_text(&not_a_list),
        invalid(
            "points",
            "wrong-type",
            "Points must be a list, not an object."
        )
    );
}

#[test]
fn phase_checks_the_cycle_length_then_the_anchor_then_the_points() {
    let bad_cycle = r#"{"amount":{"numerator":"-1","denominator":"1"},"unit":"bars"}"#;
    let bad_anchor = r#","anchor":{"frame":"-1"}"#;
    assert_eq!(
        field_of(&phase_doc(bad_cycle, bad_anchor, r#"{"frame":"-1"}"#)),
        "cycleLength.amount.numerator"
    );
    assert_eq!(
        field_of(&phase_doc(BARS, bad_anchor, r#"{"frame":"-1"}"#)),
        "anchor.frame"
    );
    assert_eq!(
        field_of(&phase_doc(BARS, "", r#"{"frame":"-1"}"#)),
        "points[0].frame"
    );
}

#[test]
fn phase_unknown_fields_name_the_operation_and_follow_the_nested_order() {
    // `phase` has no `divisions` and no `frameRounding`: it adds no positions.
    for field in ["divisions", "frameRounding", "window", "items", "count"] {
        let text = format!(
            r#"{{"version":"0.4","operation":"phase",{TIMELINE},"cycleLength":{BARS},"points":[],"{field}":1}}"#
        );
        assert_eq!(error_text(&text), unknown_field("phase", field), "{field}");
    }
    let cycle_extra = r#"{"amount":{"numerator":"1","denominator":"1"},"unit":"bars","x":1}"#;
    let amount_extra = r#"{"amount":{"numerator":"1","denominator":"1","x":1},"unit":"bars"}"#;
    assert_eq!(
        error_text(&phase_doc(cycle_extra, "", "")),
        unknown_field("phase", "cycleLength.x")
    );
    assert_eq!(
        error_text(&phase_doc(amount_extra, "", "")),
        unknown_field("phase", "cycleLength.amount.x")
    );
    // cycleLength, then the anchor, then the points.
    assert_eq!(
        field_of(&phase_doc(
            cycle_extra,
            r#","anchor":{"frame":"0","y":1}"#,
            r#"{"frame":"0","z":1}"#
        )),
        "cycleLength.x"
    );
    assert_eq!(
        field_of(&phase_doc(
            BARS,
            r#","anchor":{"frame":"0","y":1}"#,
            r#"{"frame":"0","z":1}"#
        )),
        "anchor.y"
    );
    assert_eq!(
        field_of(&phase_doc(
            BARS,
            "",
            &format!(r#"{ORIGIN},{{"frame":"0","z":1}}"#)
        )),
        "points[1].z"
    );
}

// ---------------------------------------------------------------------------
// unphase
// ---------------------------------------------------------------------------

#[test]
fn unphase_decodes_items_divisions_and_frame_rounding_as_supplied() {
    let items = format!(
        "{},{},{}",
        item("-3", "1", "2"),
        item("0", "7", "7"),
        item(ABOVE_BOUND, "0", "1")
    );
    let request = unphase_of(&unphase_doc(
        BARS,
        "",
        &items,
        r#","divisions":[5,7,5],"frameRounding":"nearest""#,
    ));
    assert_eq!(request.version.as_str(), "0.4");
    assert_eq!(request.cycle_length, cycle_length("1", "1", "bars"));
    assert_eq!(request.anchor, None);
    assert_eq!(request.items.len(), 3);
    assert_eq!(
        request.items.first(),
        Some(&UnphaseItem {
            cycle: SignedExactText::parse("-3").expect("signed"),
            phase: fraction_input("1", "2"),
        })
    );
    // A phase of 1 (7/7) and a cycle beyond the bound are value checks.
    assert_eq!(
        request.items.get(1).map(|entry| entry.phase.clone()),
        Some(fraction_input("7", "7"))
    );
    assert_eq!(
        request.items.get(2).map(|entry| entry.cycle.to_string()),
        Some(ABOVE_BOUND.to_owned())
    );
    assert_eq!(request.divisions.len(), 3, "as supplied, with the repeat");
    assert_eq!(request.frame_rounding.as_deref(), Some("nearest"));
    // Optional fields omitted.
    let request = unphase_of(&unphase_doc(BARS, "", &item("1", "0", "1"), ""));
    assert!(request.divisions.is_empty());
    assert_eq!(request.frame_rounding, None);
    // An empty `items` is valid; so is a very long one (a step 6 count).
    assert!(unphase_of(&unphase_doc(BARS, "", "", "")).items.is_empty());
    let many = vec![item("0", "0", "1"); 10_001].join(",");
    assert_eq!(
        unphase_of(&unphase_doc(BARS, "", &many, "")).items.len(),
        10_001
    );
}

#[test]
fn an_unphase_item_requires_its_cycle_and_its_phase_with_their_own_wording() {
    let no_cycle = format!(r#"{{"phase":{}}}"#, fr("0", "1"));
    assert_eq!(
        error_text(&unphase_doc(BARS, "", &no_cycle, "")),
        invalid("items[0].cycle", "required", "Items[0] is missing cycle.")
    );
    let items = format!(r#"{},{{"cycle":"1"}}"#, item("0", "0", "1"));
    assert_eq!(
        error_text(&unphase_doc(BARS, "", &items, "")),
        invalid("items[1].phase", "required", "Items[1] is missing phase.")
    );
    // The cycle is read before the phase.
    assert_eq!(field_of(&unphase_doc(BARS, "", "{}", "")), "items[0].cycle");
    // An entry that is not an object.
    assert_eq!(
        error_text(&unphase_doc(BARS, "", "5", "")),
        invalid(
            "items[0]",
            "wrong-type",
            "Items[0] must be an object, not a number."
        )
    );
}

#[test]
fn an_unphase_cycle_is_signed_canonical_decimal_text() {
    for bad in ["+1", "-0", "01", "-01", "1.5", "", " 1", "--1"] {
        let items = format!(r#"{{"cycle":"{bad}","phase":{}}}"#, fr("0", "1"));
        assert_eq!(
            error_text(&unphase_doc(BARS, "", &items, "")),
            invalid(
                "items[0].cycle",
                "decimal-text",
                "Items[0] cycle must be written as digits with an optional minus sign, no leading zeros, such as 3, 0 or -3."
            ),
            "{bad:?}"
        );
    }
    for good in ["0", "7", "-7", "1009999"] {
        assert!(
            decode_any_request(unphase_doc(BARS, "", &item(good, "0", "1"), "").as_bytes()).is_ok(),
            "{good}"
        );
    }
    let items = format!(r#"{{"cycle":3,"phase":{}}}"#, fr("0", "1"));
    assert_eq!(
        error_text(&unphase_doc(BARS, "", &items, "")),
        invalid(
            "items[0].cycle",
            "wrong-type",
            "Items[0] cycle must be text, not a number."
        )
    );
}

#[test]
fn an_unphase_phase_is_an_unsigned_fraction_text() {
    let items = r#"{"cycle":"0","phase":{"numerator":"-1","denominator":"2"}}"#;
    assert_eq!(
        error_text(&unphase_doc(BARS, "", items, "")),
        invalid(
            "items[0].phase.numerator",
            "decimal-text",
            "Items[0] phase numerator must be written as digits with no sign and no leading zeros, such as 3 or 0."
        )
    );
    let items = r#"{"cycle":"0","phase":{"numerator":"1","denominator":"02"}}"#;
    assert_eq!(
        field_of(&unphase_doc(BARS, "", items, "")),
        "items[0].phase.denominator"
    );
    let items = r#"{"cycle":"0","phase":{"numerator":"1"}}"#;
    assert_eq!(
        error_text(&unphase_doc(BARS, "", items, "")),
        invalid(
            "items[0].phase.denominator",
            "required",
            "The request has no items[0].phase.denominator."
        )
    );
}

#[test]
fn unphase_checks_each_entry_then_divisions_then_frame_rounding() {
    let bad_item = r#"{"cycle":"+1","phase":{"numerator":"0","denominator":"1"}}"#;
    // Entries (cycle, phase numerator, phase denominator), in order, before the
    // optional fields; the cycle length and the anchor come before the entries.
    assert_eq!(
        field_of(&unphase_doc(
            BARS,
            "",
            bad_item,
            r#","divisions":["x"],"frameRounding":1"#
        )),
        "items[0].cycle"
    );
    assert_eq!(
        field_of(&unphase_doc(
            BARS,
            "",
            &item("0", "0", "1"),
            r#","frameRounding":1,"divisions":["x"]"#
        )),
        "divisions[0]"
    );
    assert_eq!(
        field_of(&unphase_doc(
            BARS,
            r#","anchor":{"frame":"-1"}"#,
            bad_item,
            ""
        )),
        "anchor.frame"
    );
    // The lowest entry first.
    let items = format!(
        r#"{},{{"cycle":"x","phase":{}}},{bad_item}"#,
        item("0", "0", "1"),
        fr("0", "1")
    );
    assert_eq!(
        field_of(&unphase_doc(BARS, "", &items, "")),
        "items[1].cycle"
    );
}

#[test]
fn unphase_unknown_fields_name_the_operation() {
    for field in ["points", "window", "count", "cycleLengths"] {
        let text = format!(
            r#"{{"version":"0.4","operation":"unphase",{TIMELINE},"cycleLength":{BARS},"items":[],"{field}":1}}"#
        );
        assert_eq!(
            error_text(&text),
            unknown_field("unphase", field),
            "{field}"
        );
    }
    let items = r#"{"cycle":"0","phase":{"numerator":"0","denominator":"1"},"extra":1}"#;
    assert_eq!(
        error_text(&unphase_doc(BARS, "", items, "")),
        unknown_field("unphase", "items[0].extra")
    );
    let items = r#"{"cycle":"0","phase":{"numerator":"0","denominator":"1","extra":1}}"#;
    assert_eq!(
        error_text(&unphase_doc(BARS, "", items, "")),
        unknown_field("unphase", "items[0].phase.extra")
    );
}

// ---------------------------------------------------------------------------
// coincidence
// ---------------------------------------------------------------------------

#[test]
fn coincidence_decodes_the_cycle_lengths_the_anchor_the_count_and_the_options() {
    let cycles = format!("{BARS},{BARS}");
    let request = coincidence_of(&coincidence_doc(
        &cycles,
        &format!(r#","anchor":{ORIGIN},"count":7,"divisions":[4],"frameRounding":"nearest""#),
    ));
    assert_eq!(request.version.as_str(), "0.4");
    assert_eq!(request.cycle_lengths.len(), 2);
    assert!(request.anchor.is_some());
    assert_eq!(request.count, Some(whole(7)));
    assert_eq!(request.divisions.len(), 1);
    assert_eq!(request.frame_rounding.as_deref(), Some("nearest"));
    // Optional fields omitted: the engine applies the defaults (anchor the
    // origin, count 3).
    let request = coincidence_of(&coincidence_doc(BARS, ""));
    assert_eq!(request.anchor, None);
    assert_eq!(request.count, None);
    assert!(request.divisions.is_empty());
    assert_eq!(request.frame_rounding, None);
}

#[test]
fn the_decoder_keeps_the_coincidence_values_the_engine_judges() {
    // An empty list, 17 entries, a count below 0 or above 1,000, and a unit
    // that mixes spans with seconds in an uneven meter are step 6 and 7 checks.
    assert!(
        coincidence_of(&coincidence_doc("", ""))
            .cycle_lengths
            .is_empty()
    );
    let seventeen = vec![BARS; 17].join(",");
    assert_eq!(
        coincidence_of(&coincidence_doc(&seventeen, ""))
            .cycle_lengths
            .len(),
        17
    );
    for (text, count) in [("-1", "-1"), ("1001", "1001"), ("0", "0"), ("1000", "1000")] {
        let request = coincidence_of(&coincidence_doc(BARS, &format!(r#","count":{text}"#)));
        assert_eq!(request.count, WholeNumber::parse(count), "{text}");
    }
    let uneven = format!(
        r#"{{"version":"0.4","operation":"coincidence","tempo":{{"value":"120","note":"quarter"}},"meter":{{"numerator":7,"denominator":8}},"beatGrouping":[2,2,3],"sampleRate":48000,"cycleLengths":[{{"amount":{},"unit":"spans"}},{{"amount":{},"unit":"seconds"}}]}}"#,
        fr("1", "1"),
        fr("1", "2")
    );
    assert_eq!(coincidence_of(&uneven).cycle_lengths.len(), 2);
}

#[test]
fn coincidence_requires_the_cycle_lengths_and_checks_the_shapes_in_order() {
    let none = format!(r#"{{"version":"0.4","operation":"coincidence",{TIMELINE}}}"#);
    assert_eq!(
        error_text(&none),
        invalid(
            "cycleLengths",
            "required",
            "The request has no cycleLengths."
        )
    );
    assert_eq!(
        error_text(&format!(
            r#"{{"version":"0.4","operation":"coincidence",{TIMELINE},"cycleLengths":{{}}}}"#
        )),
        invalid(
            "cycleLengths",
            "wrong-type",
            "Cycle lengths must be a list, not an object."
        )
    );
    // Entries (lowest index first), then the anchor, the count, the divisions
    // and the frame rounding.
    let bad = r#"{"amount":{"numerator":"-1","denominator":"1"},"unit":"bars"}"#;
    assert_eq!(
        field_of(&coincidence_doc(
            &format!("{BARS},{bad},{bad}"),
            r#","anchor":{"frame":"-1"}"#
        )),
        "cycleLengths[1].amount.numerator"
    );
    let tail = |order: &[&str]| -> String {
        let parts: Vec<&str> = order.to_vec();
        format!(",{}", parts.join(","))
    };
    let anchor = r#""anchor":{"frame":"-1"}"#;
    let count = r#""count":1.5"#;
    let divisions = r#""divisions":["x"]"#;
    let rounding = r#""frameRounding":1"#;
    assert_eq!(
        field_of(&coincidence_doc(
            BARS,
            &tail(&[rounding, divisions, count, anchor])
        )),
        "anchor.frame"
    );
    assert_eq!(
        field_of(&coincidence_doc(BARS, &tail(&[rounding, divisions, count]))),
        "count"
    );
    assert_eq!(
        field_of(&coincidence_doc(BARS, &tail(&[rounding, divisions]))),
        "divisions[0]"
    );
    assert_eq!(
        field_of(&coincidence_doc(BARS, &tail(&[rounding]))),
        "frameRounding"
    );
}

#[test]
fn the_coincidence_count_is_a_whole_number_with_its_own_example() {
    assert_eq!(
        error_text(&coincidence_doc(BARS, r#","count":1.5"#)),
        invalid(
            "count",
            "whole-number",
            "Count must be written as a whole number, such as 3."
        )
    );
    assert_eq!(
        error_text(&coincidence_doc(BARS, r#","count":"3""#)),
        invalid(
            "count",
            "wrong-type",
            "Count must be a whole number, not text."
        )
    );
    // Other whole-number fields keep their own example.
    let text = grid_doc("0.4", "").replace(r#""sampleRate":48000"#, r#""sampleRate":48000.5"#);
    assert_eq!(
        error_text(&text),
        invalid(
            "sampleRate",
            "whole-number",
            "Sample rate must be written as a whole number, such as 48000."
        )
    );
}

#[test]
fn coincidence_unknown_fields_name_the_operation() {
    for field in ["cycleLength", "points", "items", "window"] {
        let text = coincidence_doc(BARS, &format!(r#","{field}":1"#));
        assert_eq!(error_text(&text), unknown_field("coincidence", field));
    }
    let cycles =
        format!(r#"{BARS},{{"amount":{{"numerator":"1","denominator":"1"}},"unit":"bars","x":1}}"#);
    assert_eq!(
        error_text(&coincidence_doc(&cycles, "")),
        unknown_field("coincidence", "cycleLengths[1].x")
    );
    assert_eq!(
        error_text(&coincidence_doc(BARS, r#","anchor":{"frame":"1","x":1}"#)),
        unknown_field("coincidence", "anchor.x")
    );
}

// ---------------------------------------------------------------------------
// The five result kinds and their compact encoding
// ---------------------------------------------------------------------------

fn fraction(numerator: &str, denominator: &str) -> Fraction {
    Fraction {
        numerator: numerator.to_owned(),
        denominator: denominator.to_owned(),
    }
}

fn bounds(first: &str, end: &str, count: &str) -> WindowBounds {
    WindowBounds {
        first_frame: first.to_owned(),
        end_frame_exclusive: end.to_owned(),
        frame_count: count.to_owned(),
    }
}

fn unavailable() -> UnavailableSpan {
    UnavailableSpan {
        division: 24_001,
        span: 2,
        first_bar: None,
        last_bar: None,
        reason: "step-shorter-than-one-frame".to_owned(),
        frames_per_step: fraction("24000", "24001"),
    }
}

const UNAVAILABLE_TEXT: &str = r#"{"division":24001,"span":2,"reason":"step-shorter-than-one-frame","framesPerStep":{"numerator":"24000","denominator":"24001"}}"#;

#[test]
fn a_window_result_is_written_in_the_contracts_key_order_and_read_back() {
    let result = WindowResult {
        version: "0.4".to_owned(),
        window: bounds("1", "2", "1"),
        positions: Vec::new(),
        unavailable_spans: vec![unavailable()],
    };
    let text = format!(
        r#"{{"kind":"window-result","version":"0.4","window":{{"firstFrame":"1","endFrameExclusive":"2","frameCount":"1"}},"positions":[],"unavailableSpans":[{UNAVAILABLE_TEXT}]}}"#
    );
    assert_eq!(encode_answer(&Answer::Window(result.clone())), text);
    assert_eq!(
        decode_answer(&text),
        Ok(AnswerOutcome::Answer(Answer::Window(result.clone())))
    );
    assert_eq!(Answer::from(result.clone()), Answer::Window(result));
}

#[test]
fn a_count_result_carries_the_count_as_decimal_text() {
    let result = CountResult {
        version: "0.4".to_owned(),
        window: bounds("0", "4000000000000", "4000000000000"),
        count: "4000008000000".to_owned(),
        unavailable_spans: Vec::new(),
    };
    let text = r#"{"kind":"count-result","version":"0.4","window":{"firstFrame":"0","endFrameExclusive":"4000000000000","frameCount":"4000000000000"},"count":"4000008000000","unavailableSpans":[]}"#;
    assert_eq!(encode_answer(&Answer::Count(result.clone())), text);
    assert_eq!(
        decode_answer(text),
        Ok(AnswerOutcome::Answer(Answer::Count(result.clone())))
    );
    assert_eq!(Answer::from(result.clone()), Answer::Count(result));
}

fn phase_point() -> PhasePoint {
    PhasePoint {
        coordinate: MusicalCoordinate {
            bar: 2,
            span: 1,
            fraction: fraction("0", "1"),
        },
        cycle: "-3".to_owned(),
        phase: fraction("1", "3"),
    }
}

const PHASE_POINT_TEXT: &str = r#"{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"cycle":"-3","phase":{"numerator":"1","denominator":"3"}}"#;

#[test]
fn a_phase_result_writes_the_cycle_summary_only_when_it_has_one() {
    let mut result = PhaseResult {
        version: "0.4".to_owned(),
        cycle_frames: Some(fraction("165375", "2")),
        loop_cycles: Some("2".to_owned()),
        loop_frames: Some("165375".to_owned()),
        points: vec![phase_point()],
    };
    let with = format!(
        r#"{{"kind":"phase-result","version":"0.4","cycleFrames":{{"numerator":"165375","denominator":"2"}},"loopCycles":"2","loopFrames":"165375","points":[{PHASE_POINT_TEXT}]}}"#
    );
    assert_eq!(encode_answer(&Answer::Phase(result.clone())), with);
    assert_eq!(
        decode_answer(&with),
        Ok(AnswerOutcome::Answer(Answer::Phase(result.clone())))
    );
    result.cycle_frames = None;
    result.loop_cycles = None;
    result.loop_frames = None;
    let without =
        format!(r#"{{"kind":"phase-result","version":"0.4","points":[{PHASE_POINT_TEXT}]}}"#);
    assert_eq!(encode_answer(&Answer::Phase(result.clone())), without);
    assert_eq!(
        decode_answer(&without),
        Ok(AnswerOutcome::Answer(Answer::Phase(result.clone())))
    );
    assert_eq!(Answer::from(result.clone()), Answer::Phase(result));
}

#[test]
fn an_unphase_result_is_an_offset_shaped_result_with_the_cycle_summary() {
    let result = UnphaseResult {
        version: "0.4".to_owned(),
        cycle_frames: Some(fraction("96000", "1")),
        loop_cycles: Some("1".to_owned()),
        loop_frames: Some("96000".to_owned()),
        points: Vec::new(),
        unavailable_spans: vec![unavailable()],
    };
    let with = format!(
        r#"{{"kind":"unphase-result","version":"0.4","cycleFrames":{{"numerator":"96000","denominator":"1"}},"loopCycles":"1","loopFrames":"96000","points":[],"unavailableSpans":[{UNAVAILABLE_TEXT}]}}"#
    );
    assert_eq!(encode_answer(&Answer::Unphase(result.clone())), with);
    assert_eq!(
        decode_answer(&with),
        Ok(AnswerOutcome::Answer(Answer::Unphase(result.clone())))
    );
    let bare = UnphaseResult {
        cycle_frames: None,
        loop_cycles: None,
        loop_frames: None,
        unavailable_spans: Vec::new(),
        ..result.clone()
    };
    assert_eq!(
        encode_answer(&Answer::Unphase(bare.clone())),
        r#"{"kind":"unphase-result","version":"0.4","points":[],"unavailableSpans":[]}"#
    );
    assert_eq!(Answer::from(bare.clone()), Answer::Unphase(bare));
}

#[test]
fn a_coincidence_result_writes_the_period_fields_it_has_in_order() {
    let result = CoincidenceResult {
        version: "0.4".to_owned(),
        period_frames: Some(fraction("168000", "1")),
        period_seconds: Some(fraction("7", "2")),
        period_spans: Some(fraction("6", "1")),
        period_bars: None,
        period_whole_notes: None,
        points: Vec::new(),
        unavailable_spans: Vec::new(),
    };
    let all = r#"{"kind":"coincidence-result","version":"0.4","periodFrames":{"numerator":"168000","denominator":"1"},"periodSeconds":{"numerator":"7","denominator":"2"},"periodSpans":{"numerator":"6","denominator":"1"},"points":[],"unavailableSpans":[]}"#;
    assert_eq!(encode_answer(&Answer::Coincidence(result.clone())), all);
    assert_eq!(
        decode_answer(all),
        Ok(AnswerOutcome::Answer(Answer::Coincidence(result.clone())))
    );
    // All cycles in spans, in a grouping whose period is not whole bars: the
    // period in spans alone.
    let spans_only = CoincidenceResult {
        period_frames: None,
        period_seconds: None,
        ..result.clone()
    };
    assert_eq!(
        encode_answer(&Answer::Coincidence(spans_only.clone())),
        r#"{"kind":"coincidence-result","version":"0.4","periodSpans":{"numerator":"6","denominator":"1"},"points":[],"unavailableSpans":[]}"#
    );
    // Every cycle in a time unit: the period in frames and seconds.
    let time_only = CoincidenceResult {
        period_spans: None,
        ..result.clone()
    };
    assert_eq!(
        encode_answer(&Answer::Coincidence(time_only.clone())),
        r#"{"kind":"coincidence-result","version":"0.4","periodFrames":{"numerator":"168000","denominator":"1"},"periodSeconds":{"numerator":"7","denominator":"2"},"points":[],"unavailableSpans":[]}"#
    );
    assert_eq!(
        Answer::from(spans_only.clone()),
        Answer::Coincidence(spans_only)
    );
}

#[test]
fn a_reader_ignores_result_fields_it_does_not_know_and_errors_carry_0_4() {
    let text = r#"{"kind":"count-result","version":"0.4","window":{"firstFrame":"0","endFrameExclusive":"1","frameCount":"1","later":true},"count":"1","unavailableSpans":[],"addedLater":[1]}"#;
    let Ok(AnswerOutcome::Answer(Answer::Count(result))) = decode_answer(text) else {
        panic!("a count result");
    };
    assert_eq!(result.count, "1");
    // A kind of the right shape for another kind is not read.
    assert!(decode_answer(r#"{"kind":"count-result","version":"0.4"}"#).is_err());
    assert!(decode_answer(r#"{"kind":"window-result","version":"0.4","count":"1"}"#).is_err());
    // An error outcome of 0.4 is written as for every operation.
    let error = ContractError::window_endpoint_limit()
        .at_version(&ContractVersion::parse("0.4").expect("0.4"));
    assert_eq!(
        encode_answer_outcome(&Err(error.clone())),
        encode_error(&error)
    );
    assert_eq!(
        decode_answer(&encode_error(&error)),
        Ok(AnswerOutcome::Error(error))
    );
}

// ---------------------------------------------------------------------------
// The fixtures: every new result fixture's request decodes and its expected
// document is read and written back byte for byte
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct FileExpected {
    expected: Box<RawValue>,
}

/// JSON text with the whitespace outside strings removed: the compact form the
/// contract's encoders write.
fn compact(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    let (mut in_string, mut escaped) = (false, false);
    for ch in json.chars() {
        if in_string {
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
        } else if ch == '"' {
            in_string = true;
            out.push(ch);
        } else if !ch.is_whitespace() {
            out.push(ch);
        }
    }
    out
}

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
fn every_new_result_fixture_parses_its_request_decodes_and_the_result_re_encodes_byte_for_byte() {
    let mut counts = [0_usize; 5];
    for (folder, kind) in [
        ("window", "window-result"),
        ("count", "count-result"),
        ("phase", "phase-result"),
        ("unphase", "unphase-result"),
        ("coincidence", "coincidence-result"),
    ] {
        for (path, text) in files_in(folder) {
            assert!(
                text.len() <= 60_000,
                "{path}: a stored fixture is at most 60,000 bytes"
            );
            let example =
                parse_operation_example(&text).unwrap_or_else(|error| panic!("{path}: {error:?}"));
            assert!(path.ends_with(&format!("{}.json", example.name)), "{path}");
            assert!(!example.description.is_empty(), "{path}");
            let request = decode_any_request(example.request.as_bytes())
                .unwrap_or_else(|error| panic!("{path}: {error:?}"));
            assert_eq!(request.version().as_str(), "0.4", "{path}");
            let AnswerOutcome::Answer(answer) = &example.expected else {
                panic!("{path}: a result fixture expects a result");
            };
            let (index, operation) = match (&request, answer) {
                (AnyRequest::Window(_), Answer::Window(result)) => {
                    assert_eq!(result.version, "0.4", "{path}");
                    (0, Operation::Window)
                }
                (AnyRequest::Count(_), Answer::Count(result)) => {
                    assert_eq!(result.version, "0.4", "{path}");
                    (1, Operation::Count)
                }
                (AnyRequest::Phase(request), Answer::Phase(result)) => {
                    assert_eq!(result.points.len(), request.points.len(), "{path}");
                    (2, Operation::Phase)
                }
                (AnyRequest::Unphase(request), Answer::Unphase(result)) => {
                    assert_eq!(result.points.len(), request.items.len(), "{path}");
                    (3, Operation::Unphase)
                }
                (AnyRequest::Coincidence(_), Answer::Coincidence(result)) => {
                    assert_eq!(result.version, "0.4", "{path}");
                    (4, Operation::Coincidence)
                }
                other => panic!("{path}: request and result differ: {other:?}"),
            };
            assert_eq!(request.operation(), operation, "{path}");
            if let Answer::Window(result) = answer {
                let first: u128 = result.window.first_frame.parse().expect("a frame");
                let end: u128 = result.window.end_frame_exclusive.parse().expect("a frame");
                assert_eq!(
                    result.window.frame_count,
                    (end - first).to_string(),
                    "{path}"
                );
            }
            // The expected document is read and written back byte for byte: the
            // key order and the compact form are the contract's.
            let file: FileExpected =
                serde_json::from_str(&text).unwrap_or_else(|error| panic!("{path}: {error}"));
            assert!(file.expected.get().contains(kind), "{path}");
            assert_eq!(
                encode_answer(answer),
                compact(file.expected.get()),
                "{path}"
            );
            counts[index] += 1;
        }
    }
    assert_eq!(
        counts,
        [31, 13, 12, 6, 11],
        "window, count, phase, unphase, coincidence"
    );
}

const PHASE_EXAMPLE: &str = r#"{"name":"x","description":"d","request":{"version":"0.4","operation":"phase"},"expected":{"kind":"phase-result","version":"0.4","cycleFrames":{"numerator":"165375","denominator":"2"},"loopCycles":"2","loopFrames":"165375","points":[]}}"#;
const COINCIDENCE_EXAMPLE: &str = r#"{"name":"x","description":"d","request":{"version":"0.4","operation":"coincidence"},"expected":{"kind":"coincidence-result","version":"0.4","periodFrames":{"numerator":"2","denominator":"1"},"periodSeconds":{"numerator":"1","denominator":"24000"},"points":[],"unavailableSpans":[]}}"#;

#[test]
fn the_example_parser_refuses_a_result_the_contract_does_not_write() {
    assert!(parse_operation_example(PHASE_EXAMPLE).is_ok());
    assert!(parse_operation_example(COINCIDENCE_EXAMPLE).is_ok());
    // The cycle summary is written in full or not at all, and its loop figures
    // are the denominator and the numerator of the cycle in frames.
    for part in [
        r#""cycleFrames":{"numerator":"165375","denominator":"2"},"#,
        r#""loopCycles":"2","#,
        r#""loopFrames":"165375","#,
    ] {
        assert!(
            parse_operation_example(&PHASE_EXAMPLE.replace(part, "")).is_err(),
            "{part}"
        );
    }
    assert!(
        parse_operation_example(
            &PHASE_EXAMPLE.replace(r#""loopCycles":"2""#, r#""loopCycles":"3""#)
        )
        .is_err(),
        "loopCycles is the denominator of cycleFrames"
    );
    assert!(
        parse_operation_example(
            &PHASE_EXAMPLE.replace(r#""loopFrames":"165375""#, r#""loopFrames":"165376""#)
        )
        .is_err(),
        "loopFrames is the numerator of cycleFrames"
    );
    let bare = PHASE_EXAMPLE.replace(
        r#""cycleFrames":{"numerator":"165375","denominator":"2"},"loopCycles":"2","loopFrames":"165375","#,
        "",
    );
    assert!(
        parse_operation_example(&bare).is_ok(),
        "no summary is valid"
    );
    // periodFrames and periodSeconds come together; periodSpans stands alone.
    assert!(
        parse_operation_example(&COINCIDENCE_EXAMPLE.replace(
            r#""periodSeconds":{"numerator":"1","denominator":"24000"},"#,
            ""
        ))
        .is_err()
    );
    assert!(
        parse_operation_example(
            &COINCIDENCE_EXAMPLE
                .replace(r#""periodFrames":{"numerator":"2","denominator":"1"},"#, "")
        )
        .is_err()
    );
    let spans_only = COINCIDENCE_EXAMPLE
        .replace(
            r#""periodFrames":{"numerator":"2","denominator":"1"},"periodSeconds":{"numerator":"1","denominator":"24000"},"#,
            r#""periodSpans":{"numerator":"4","denominator":"1"},"#,
        );
    assert!(parse_operation_example(&spans_only).is_ok());
    // A phase is at least 0 and below 1.
    let with_point = |phase: &str| {
        PHASE_EXAMPLE.replace(
            r#""points":[]"#,
            &format!(
                r#""points":[{{"coordinate":{{"bar":1,"span":1,"fraction":{{"numerator":"0","denominator":"1"}}}},"cycle":"0","phase":{phase}}}]"#
            ),
        )
    };
    assert!(parse_operation_example(&with_point(r#"{"numerator":"2","denominator":"3"}"#)).is_ok());
    assert!(parse_operation_example(&with_point(r#"{"numerator":"0","denominator":"1"}"#)).is_ok());
    assert!(
        parse_operation_example(&with_point(r#"{"numerator":"1","denominator":"1"}"#)).is_err(),
        "a phase of 1 is never written"
    );
    assert!(
        parse_operation_example(&with_point(r#"{"numerator":"3","denominator":"2"}"#)).is_err()
    );
}

// ---------------------------------------------------------------------------
// The raw-input cases of contract 0.4: the 38 new files and the two changed
// ---------------------------------------------------------------------------

fn raw_case(name: &str) -> RawInputCase {
    let path = format!("{FIXTURES}/raw/{name}.json");
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    parse_raw_input_case(&text).unwrap_or_else(|error| panic!("{path}: {error:?}"))
}

/// The raw cases the shared decoder itself answers (steps 1 to 5), with the two
/// changed existing files.
const DECODER_CASES: [&str; 14] = [
    "count-with-frame-rounding",
    "window-with-grid-field",
    "phase-instant-item-form",
    "phase-negative-cycle",
    "unphase-cycle-plus-sign",
    "unphase-missing-phase",
    "unphase-phase-negative",
    "window-first-frame-sign",
    "operation-not-in-0-4",
    "operation-window-in-0-3-request",
    "operation-phase-in-0-2-request",
    "operation-count-in-0-1-request",
    "unsupported-version-0-9",
    "version-99-0",
];

/// The raw cases that pass the decoder and are refused at steps 6 and 7 by the
/// engine, each with the contract constructor that builds its recorded error.
fn engine_cases() -> Vec<(&'static str, ContractError)> {
    vec![
        (
            "window-end-before-first",
            ContractError::window_end_before_first(),
        ),
        (
            "window-beyond-the-endpoint-time",
            ContractError::window_endpoint_limit(),
        ),
        (
            "window-beyond-the-endpoint-nearest-frame",
            ContractError::window_endpoint_limit(),
        ),
        (
            "window-beyond-the-endpoint-fractional-end",
            ContractError::window_endpoint_limit(),
        ),
        (
            "count-beyond-the-endpoint-time",
            ContractError::window_endpoint_limit(),
        ),
        (
            "count-beyond-the-endpoint-nearest-frame",
            ContractError::window_endpoint_limit(),
        ),
        (
            "window-assign-not-allowed",
            ContractError::allowed_value("assign"),
        ),
        (
            "window-5001-bars-over-the-cap",
            ContractError::window_positions_limit(),
        ),
        (
            "window-one-beyond-the-positions-limit",
            ContractError::window_positions_limit(),
        ),
        (
            "window-control-grid-for-the-bar-is-refused",
            ContractError::positions_limit(),
        ),
        (
            "grid-0-4-error-carries-0-4",
            ContractError::positive_whole_number("startBar"),
        ),
        (
            "phase-zero-cycle",
            ContractError::greater_than_zero_at("cycleLength.amount"),
        ),
        (
            "phase-unit-not-allowed",
            ContractError::allowed_value("cycleLength.unit"),
        ),
        (
            "phase-instant-beyond-the-last-bar",
            ContractError::located_bar_limit("points[0]"),
        ),
        (
            "phase-cycle-index-beyond-bound",
            ContractError::unrepresentable_at("points[0]"),
        ),
        (
            "unphase-phase-one",
            ContractError::fraction_range("items[0].phase"),
        ),
        (
            "unphase-before-origin",
            ContractError::cycle_before_origin("items[0].cycle"),
        ),
        (
            "unphase-bar-beyond-the-limit",
            ContractError::cycle_bar_limit("items[0].cycle"),
        ),
        (
            "coincidence-no-cycles",
            ContractError::cycle_lengths_empty(),
        ),
        (
            "coincidence-too-many-cycles",
            ContractError::cycles_per_request(),
        ),
        (
            "coincidence-zero-cycle",
            ContractError::greater_than_zero_at("cycleLengths[0].amount"),
        ),
        (
            "coincidence-unit-mix",
            ContractError::unit_mix("cycleLengths[1].unit"),
        ),
        (
            "coincidence-count-negative",
            ContractError::coincidence_count_range(),
        ),
        (
            "coincidence-count-over-limit",
            ContractError::coincidence_count_limit(),
        ),
        (
            "coincidence-point-beyond-the-last-bar",
            ContractError::coincidence_point_bar_limit(),
        ),
        (
            "coincidence-period-beyond-bound",
            ContractError::unrepresentable_at("cycleLengths"),
        ),
    ]
}

#[test]
fn the_decoder_returns_exactly_the_recorded_error_of_each_decoder_level_raw_case() {
    for name in DECODER_CASES {
        let case = raw_case(name);
        assert_eq!(case.name, name);
        let error = decode_any_request(&case.input.to_bytes()).expect_err(name);
        assert_eq!(error, case.expected, "{name}");
        assert_eq!(encode_error(&error), encode_error(&case.expected), "{name}");
    }
    // The ten-name message of the contract, word for word, and the gating cases.
    assert_eq!(raw_case("operation-not-in-0-4").expected.message, TEN_NAMES);
    assert_eq!(raw_case("operation-not-in-0-4").expected.version, "0.4");
    let case = raw_case("operation-window-in-0-3-request");
    assert_eq!(
        (
            case.expected.version.as_str(),
            case.expected.message.as_str()
        ),
        ("0.3", FIVE_NAMES)
    );
    let case = raw_case("operation-phase-in-0-2-request");
    assert_eq!(
        (
            case.expected.version.as_str(),
            case.expected.message.as_str()
        ),
        ("0.2", THREE_NAMES)
    );
    let case = raw_case("operation-count-in-0-1-request");
    assert_eq!(case.expected.version, "0.1");
    assert_eq!(case.expected.rule.as_deref(), Some("unknown-field"));
    // The two changed existing cases list the eight versions.
    for (name, requested) in [("version-99-0", "99.0"), ("unsupported-version-0-9", "0.9")] {
        let case = raw_case(name);
        assert_eq!(case.expected.version, "0.1", "{name}");
        assert_eq!(case.expected.requested_version.as_deref(), Some(requested));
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
            ),
            "{name}"
        );
        assert_eq!(
            case.expected.message,
            format!(
                "Contract version {requested} is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8."
            ),
            "{name}"
        );
    }
}

#[test]
fn the_engine_level_raw_cases_pass_the_decoder_and_record_the_constructors_wording() {
    let cases = engine_cases();
    assert_eq!(
        cases.len() + DECODER_CASES.len(),
        40,
        "the 38 new raw cases and the 2 changed ones"
    );
    let four = ContractVersion::parse("0.4").expect("0.4");
    for (name, constructed) in cases {
        let case = raw_case(name);
        assert_eq!(case.name, name);
        let decoded = decode_any_request(&case.input.to_bytes());
        assert!(
            decoded.is_ok(),
            "{name} is a value fault, not a shape fault: {decoded:?}"
        );
        assert_eq!(
            case.expected,
            constructed.clone().at_version(&four),
            "{name}: the recorded error is what the contract's constructor builds"
        );
        assert_eq!(case.expected.version, "0.4", "{name}");
        assert_eq!(
            encode_error(&case.expected),
            encode_error(&constructed.at_version(&four)),
            "{name}"
        );
    }
}

#[test]
fn the_unit_mix_case_decodes_because_only_the_engine_has_the_meter() {
    // The contract crate defines the rule name and its message; the engine
    // raises it, because telling equal spans from unequal ones needs the meter.
    let case = raw_case("coincidence-unit-mix");
    let request = match decode_any_request(&case.input.to_bytes()) {
        Ok(AnyRequest::Coincidence(request)) => request,
        other => panic!("the decoder reads the request: {other:?}"),
    };
    assert_eq!(request.cycle_lengths.len(), 2);
    assert_eq!(case.expected.rule.as_deref(), Some("unit-mix"));
    assert_eq!(case.expected.code, ErrorCode::InvalidField);
    assert_eq!(case.expected.field.as_deref(), Some("cycleLengths[1].unit"));
}

#[test]
fn the_window_endpoint_and_cap_cases_pin_their_recorded_limits() {
    for name in [
        "window-beyond-the-endpoint-time",
        "window-beyond-the-endpoint-nearest-frame",
        "window-beyond-the-endpoint-fractional-end",
        "count-beyond-the-endpoint-time",
        "count-beyond-the-endpoint-nearest-frame",
    ] {
        let case = raw_case(name);
        assert_eq!(case.expected.code, ErrorCode::LimitExceeded, "{name}");
        assert_eq!(
            case.expected.field.as_deref(),
            Some("window.endFrameExclusive")
        );
        let limit = case.expected.limit.as_ref().expect("a limit");
        assert_eq!(
            (limit.name.as_str(), limit.value.as_str()),
            ("bar-number", "1010000"),
            "{name}"
        );
    }
    for name in [
        "window-5001-bars-over-the-cap",
        "window-one-beyond-the-positions-limit",
    ] {
        let case = raw_case(name);
        let limit = case.expected.limit.as_ref().expect("a limit");
        assert_eq!(
            (limit.name.as_str(), limit.value.as_str()),
            ("positions", "200000"),
            "{name}"
        );
        assert_eq!(case.expected.field, None, "{name}: a window has no field");
        assert!(case.expected.suggestion.is_some(), "{name}");
    }
}

// ---------------------------------------------------------------------------
// The vocabulary: wording, rule, limits and labels
// ---------------------------------------------------------------------------

#[test]
fn the_constructors_for_the_0_4_checks_carry_the_documented_wording() {
    let cases: Vec<(ContractError, &str)> = vec![
        (
            ContractError::window_end_before_first(),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"window.endFrameExclusive","rule":"allowed-range","message":"Window end frame must be at or after the first frame."}"#,
        ),
        (
            ContractError::window_endpoint_limit(),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"window.endFrameExclusive","limit":{"name":"bar-number","value":"1010000"},"message":"Window end frame is past the end of bar 1010000."}"#,
        ),
        (
            ContractError::window_positions_limit(),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","limit":{"name":"positions","value":"200000"},"message":"This window would produce more than 200000 positions.","suggestion":"Use a shorter window, fewer divisions or a coarser division, or ask for the count."}"#,
        ),
        (
            ContractError::cycle_lengths_empty(),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"cycleLengths","rule":"allowed-range","message":"Cycle lengths must list at least one length."}"#,
        ),
        (
            ContractError::cycles_per_request(),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"cycleLengths","limit":{"name":"cycles-per-request","value":"16"},"message":"The request lists more than 16 cycle lengths."}"#,
        ),
        (
            ContractError::coincidence_count_range(),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"count","rule":"allowed-range","message":"Count must be from 0 to 1000."}"#,
        ),
        (
            ContractError::coincidence_count_limit(),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"count","limit":{"name":"coincidence-count","value":"1000"},"message":"Count is above the limit of 1000."}"#,
        ),
        (
            ContractError::coincidence_point_bar_limit(),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"count","limit":{"name":"bar-number","value":"1010000"},"message":"Count reaches a point in a bar above 1010000."}"#,
        ),
        (
            ContractError::unit_mix("cycleLengths[1].unit"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"cycleLengths[1].unit","rule":"unit-mix","message":"Cycle lengths[1] unit cannot mix spans with another unit when the beat spans are not all equal."}"#,
        ),
        (
            ContractError::greater_than_zero_at("cycleLength.amount"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"cycleLength.amount","rule":"greater-than-zero","message":"Cycle length amount must be greater than zero."}"#,
        ),
        (
            ContractError::greater_than_zero_at("cycleLengths[0].amount"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"cycleLengths[0].amount","rule":"greater-than-zero","message":"Cycle lengths[0] amount must be greater than zero."}"#,
        ),
        (
            ContractError::greater_than_zero(),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"tempo.value","rule":"greater-than-zero","message":"Tempo must be greater than zero."}"#,
        ),
        (
            ContractError::instant_item_form("points[0]"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"points[0]","rule":"item-form","message":"Points[0] must use one form: a coordinate, a frame with an optional remainder, or seconds."}"#,
        ),
        (
            ContractError::instant_item_form("anchor"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"anchor","rule":"item-form","message":"Anchor must use one form: a coordinate, a frame with an optional remainder, or seconds."}"#,
        ),
        (
            ContractError::cycle_before_origin("items[0].cycle"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[0].cycle","rule":"before-origin","message":"Items[0] cycle lands before the start of bar 1."}"#,
        ),
        (
            ContractError::cycle_bar_limit("items[0].cycle"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"items[0].cycle","limit":{"name":"bar-number","value":"1010000"},"message":"Items[0] cycle lands in a bar above 1010000."}"#,
        ),
        (
            ContractError::located_bar_limit("points[0]"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"points[0]","limit":{"name":"bar-number","value":"1010000"},"message":"Points[0] is in a bar above 1010000."}"#,
        ),
        (
            ContractError::fraction_range("items[0].phase"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[0].phase","rule":"allowed-range","message":"Items[0] phase must be at least 0 and less than 1."}"#,
        ),
        (
            ContractError::entries_per_request("items"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"items","limit":{"name":"points-per-request","value":"10000"},"message":"The request lists more than 10000 entries."}"#,
        ),
        (
            ContractError::points_per_request(),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"points","limit":{"name":"points-per-request","value":"10000"},"message":"The request lists more than 10000 points."}"#,
        ),
        (
            ContractError::required("items[0].cycle"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[0].cycle","rule":"required","message":"Items[0] is missing cycle."}"#,
        ),
        (
            ContractError::required("items[3].phase"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"items[3].phase","rule":"required","message":"Items[3] is missing phase."}"#,
        ),
        (
            ContractError::required("cycleLength"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"cycleLength","rule":"required","message":"The request has no cycleLength."}"#,
        ),
        (
            ContractError::whole_number("count"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"count","rule":"whole-number","message":"Count must be written as a whole number, such as 3."}"#,
        ),
        (
            ContractError::whole_number("sampleRate"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"sampleRate","rule":"whole-number","message":"Sample rate must be written as a whole number, such as 48000."}"#,
        ),
        (
            ContractError::unknown_field_for(Operation::Window, "startBar"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"startBar","rule":"unknown-field","message":"The request has a field the window operation does not define: startBar."}"#,
        ),
        (
            ContractError::operation_allowed_value_in(&ContractVersion::parse("0.4").expect("0.4")),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count."}"#,
        ),
        (
            ContractError::operation_allowed_value_in(&ContractVersion::parse("0.3").expect("0.3")),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate or offset."}"#,
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(encode_error(&error), expected);
    }
}

#[test]
fn the_allowed_words_of_assign_and_of_a_cycle_length_unit_are_named() {
    let message = |path: &str| ContractError::allowed_value(path).message.clone();
    assert_eq!(
        message("assign"),
        "Assign must be one of time or nearest-frame."
    );
    assert_eq!(
        message("cycleLength.unit"),
        "Cycle length unit must be one of frames, seconds, whole-notes, bars or spans."
    );
    assert_eq!(
        message("cycleLengths[2].unit"),
        "Cycle lengths[2] unit must be one of frames, seconds, whole-notes, bars or spans."
    );
    // The earlier words are unchanged.
    assert_eq!(
        message("items[0].by.unit"),
        "Items[0] unit must be one of frames, seconds, whole-notes, bars or spans."
    );
    assert_eq!(message("frameRounding"), "Frame rounding must be nearest.");
}

#[test]
fn the_new_field_paths_have_labels_in_the_contracts_words() {
    for (path, message) in [
        (
            "window.endFrameExclusive",
            "Window end frame must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
        (
            "window.firstFrame",
            "Window first frame must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
        (
            "anchor.frame",
            "Anchor frame must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
        (
            "anchor.remainder.numerator",
            "Anchor remainder numerator must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
        (
            "anchor.seconds.denominator",
            "Anchor seconds denominator must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
        (
            "cycleLength.amount.numerator",
            "Cycle length amount numerator must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
        (
            "cycleLengths[1].amount.denominator",
            "Cycle lengths[1] amount denominator must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
        (
            "items[0].phase.numerator",
            "Items[0] phase numerator must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
        (
            "points[4].coordinate.fraction.numerator",
            "Points[4] coordinate fraction numerator must be written as digits with no sign and no leading zeros, such as 3 or 0.",
        ),
    ] {
        assert_eq!(ContractError::decimal_text(path).message, message, "{path}");
    }
    assert_eq!(
        ContractError::positive_whole_number("anchor.coordinate.bar").message,
        "Anchor coordinate bar must be a whole number of 1 or more."
    );
    assert_eq!(
        ContractError::positive_whole_number("cycleLength.amount.denominator").message,
        "Cycle length amount denominator must be a whole number of 1 or more."
    );
    assert_eq!(
        ContractError::positive_whole_number("items[2].phase.denominator").message,
        "Items[2] phase denominator must be a whole number of 1 or more."
    );
}

#[test]
fn the_two_new_limits_and_the_unit_mix_rule_are_documented_and_constructible() {
    assert_eq!(limits::CYCLES_PER_REQUEST, 16);
    assert_eq!(limits::COINCIDENCE_COUNT, 1_000);
    // The reused limits keep their values.
    assert_eq!(limits::POSITIONS, 200_000);
    assert_eq!(limits::POINTS_PER_REQUEST, 10_000);
    assert_eq!(limits::BAR_NUMBER, 1_010_000);
    let summary = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md"
    ))
    .expect("the contract summary is readable");
    for needle in [
        "| `cycles-per-request` | 16 |",
        "| `coincidence-count` | 1,000 |",
        "| | `unit-mix` |",
    ] {
        assert!(summary.contains(needle), "the summary lacks {needle:?}");
    }
    for (error, name, value) in [
        (
            ContractError::cycles_per_request(),
            "cycles-per-request",
            "16",
        ),
        (
            ContractError::coincidence_count_limit(),
            "coincidence-count",
            "1000",
        ),
    ] {
        assert_eq!(error.code, ErrorCode::LimitExceeded, "{name}");
        let limit = error.limit.as_ref().expect("a limit");
        assert_eq!((limit.name.as_str(), limit.value.as_str()), (name, value));
    }
    let mix = ContractError::unit_mix("cycleLengths[1].unit");
    assert_eq!(mix.code, ErrorCode::InvalidField);
    assert_eq!(mix.rule.as_deref(), Some("unit-mix"));
    assert_eq!(mix.field.as_deref(), Some("cycleLengths[1].unit"));
    // The field paths of the summary's vocabulary list the new entries.
    let paths = summary
        .split("**`limit.name` values:**")
        .nth(1)
        .expect("the field paths paragraph")
        .split("\n### ")
        .next()
        .expect("the paragraph");
    for path in [
        "window",
        "window.firstFrame",
        "window.endFrameExclusive",
        "assign",
        "cycleLength",
        "cycleLength.amount.numerator",
        "cycleLength.unit",
        "cycleLengths",
        "cycleLengths[0]",
        "anchor",
        "anchor.frame",
        "anchor.remainder",
        "anchor.seconds",
        "items[0].cycle",
        "items[0].phase",
        "items[0].phase.numerator",
        "count",
    ] {
        assert!(
            paths.contains(&format!("`{path}`")),
            "the paths lack {path}"
        );
    }
}
