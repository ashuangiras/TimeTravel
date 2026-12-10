//! Contract 0.8 at the contract layer: the two new operations `pulses` and
//! `pulse-count`, their request and result types, the version gate and the order
//! of the decoder's checks. Written before the behaviour (commit C1, the red
//! state): the new types and names do not exist yet, so this file does not
//! compile until the contract crate has them.
//!
//! The decoder checks steps 1 to 5 only (unknown names, shape, the parsing of
//! `changes`); the rows PV1 to PV11 of the design are the ones it decides. The
//! values of steps 6 and 7 (the window's order, the cycle length, the anchor's
//! limits, the count and the limit of 10,000) belong to the engine and are in
//! its tests. The expected values are literals taken from the approved design
//! and from the source of the 0.7 build (`version.rs`, `request.rs`, the 0.2 to
//! 0.4 messages); none is computed by the code under test.

use timetravel_contract::{
    Answer, AnswerOutcome, AnyRequest, ContractError, ContractVersion, CoordinateInput,
    CycleLengthInput, ErrorCode, ExactText, Fraction, FractionInput, FramePosition, InstantInput,
    LATEST_VERSION, MusicalCoordinate, Operation, PositionDomain, PulseCountRequest,
    PulseCountResult, PulsePosition, PulsesRequest, PulsesResult, SUPPORTED_VERSIONS,
    SignedExactText, SignedFractionInput, TempoForms, WholeNumber, WindowBounds, WindowSpec,
    decode_answer, decode_any_request, encode_answer, encode_error, limits,
};

const TIMELINE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
const ORIGIN: &str =
    r#"{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}"#;
const THREE_EIGHTHS: &str =
    r#"{"amount":{"numerator":"3","denominator":"8"},"unit":"whole-notes"}"#;
const WINDOW: &str = r#"{"firstFrame":"0","endFrameExclusive":"144000"}"#;
/// A valid `changes` list: 90 BPM in 7/8 grouped 2+2+3 from bar 3.
const ENTRIES: &str = r#"[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;

const TWELVE_NAMES: &str = "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window, count, pulses or pulse-count.";
const TEN_NAMES: &str = "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count.";
const FIVE_NAMES: &str = "Operation must be one of grid, resolve, reexpress, locate or offset.";
const THREE_NAMES: &str = "Operation must be one of grid, resolve or reexpress.";

static TWELVE: [Operation; 12] = [
    Operation::Grid,
    Operation::Resolve,
    Operation::Reexpress,
    Operation::Locate,
    Operation::Offset,
    Operation::Phase,
    Operation::Unphase,
    Operation::Coincidence,
    Operation::Window,
    Operation::Count,
    Operation::Pulses,
    Operation::PulseCount,
];

// ---------------------------------------------------------------------------
// Builders and readers
// ---------------------------------------------------------------------------

/// A pulse request in which every member can be replaced by raw JSON text. The
/// defaults are a valid request: the PT1 request of the design.
struct Req {
    version: &'static str,
    sample_rate: &'static str,
    changes: Option<&'static str>,
    cycle: &'static str,
    anchor: Option<&'static str>,
    window: &'static str,
    assign: Option<&'static str>,
    frame_rounding: Option<&'static str>,
    /// Raw members appended at the end of the root.
    tail: &'static str,
}

fn req() -> Req {
    Req {
        version: "0.8",
        sample_rate: "48000",
        changes: None,
        cycle: THREE_EIGHTHS,
        anchor: Some(ORIGIN),
        window: WINDOW,
        assign: None,
        frame_rounding: None,
        tail: "",
    }
}

impl Req {
    fn text(&self, operation: &str) -> String {
        let version = self.version;
        let sample_rate = self.sample_rate;
        let cycle = self.cycle;
        let window = self.window;
        let member = |name: &str, value: Option<&str>| {
            value.map_or_else(String::new, |value| format!(r#","{name}":{value}"#))
        };
        let changes = member("changes", self.changes);
        let anchor = member("anchor", self.anchor);
        let assign = member("assign", self.assign);
        let rounding = member("frameRounding", self.frame_rounding);
        let tail = self.tail;
        format!(
            r#"{{"version":"{version}","operation":"{operation}","tempo":{{"value":"120","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":{sample_rate}{changes},"window":{window},"cycleLength":{cycle}{anchor}{assign}{rounding}{tail}}}"#
        )
    }
}

fn error_of(text: &str) -> ContractError {
    match decode_any_request(text.as_bytes()) {
        Ok(request) => panic!("expected an error, decoded {request:?}\n{text}"),
        Err(error) => error,
    }
}

/// An error in one line: the code, the field and the rule or the limit.
fn brief(error: &ContractError) -> String {
    format!(
        "{} {} {}",
        error.code.as_str(),
        error.field.as_deref().unwrap_or("-"),
        error
            .rule
            .clone()
            .or_else(|| error.limit.as_ref().map(|limit| limit.name.clone()))
            .unwrap_or_else(|| "-".to_owned())
    )
}

fn pulses_of(text: &str) -> PulsesRequest {
    match decode_any_request(text.as_bytes()) {
        Ok(AnyRequest::Pulses(request)) => request,
        other => panic!("expected a pulses request, got {other:?}\n{text}"),
    }
}

fn pulse_count_of(text: &str) -> PulseCountRequest {
    match decode_any_request(text.as_bytes()) {
        Ok(AnyRequest::PulseCount(request)) => request,
        other => panic!("expected a pulse-count request, got {other:?}\n{text}"),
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

fn fraction(numerator: &str, denominator: &str) -> Fraction {
    Fraction {
        numerator: numerator.to_owned(),
        denominator: denominator.to_owned(),
    }
}

// ---------------------------------------------------------------------------
// PG8: the operation names
// ---------------------------------------------------------------------------

#[test]
fn pg8_from_name_and_as_str_round_trip_for_all_twelve_names() {
    let names = [
        "grid",
        "resolve",
        "reexpress",
        "locate",
        "offset",
        "phase",
        "unphase",
        "coincidence",
        "window",
        "count",
        "pulses",
        "pulse-count",
    ];
    for (operation, name) in TWELVE.into_iter().zip(names) {
        assert_eq!(operation.as_str(), name);
        assert_eq!(Operation::from_name(name), Some(operation), "{name}");
    }
    assert_eq!(Operation::from_name("pulses"), Some(Operation::Pulses));
    assert_eq!(
        Operation::from_name("pulse-count"),
        Some(Operation::PulseCount)
    );
}

#[test]
fn pg8_from_name_is_exact() {
    for name in [
        "Pulses",
        "pulse",
        "pulses ",
        " pulse-count",
        "pulse_count",
        "pulsecount",
        "PULSE-COUNT",
        "frobnicate",
        "",
    ] {
        assert_eq!(Operation::from_name(name), None, "{name:?}");
    }
}

#[test]
fn pg8_all_is_still_the_ten_operations_and_all_0_8_adds_the_two() {
    assert_eq!(Operation::ALL.len(), 10);
    assert_eq!(Operation::ALL, TWELVE[..10]);
    assert!(!Operation::ALL.contains(&Operation::Pulses));
    assert!(!Operation::ALL.contains(&Operation::PulseCount));
    assert_eq!(Operation::ALL_0_8, TWELVE);
    assert_eq!(Operation::ALL_0_8[..10], Operation::ALL);
}

// ---------------------------------------------------------------------------
// PG3: the four version gates, the supported list and the latest version
// ---------------------------------------------------------------------------

fn version(text: &str) -> ContractVersion {
    ContractVersion::parse(text).expect("written major.minor")
}

#[test]
fn pg3_the_supported_versions_are_eight_and_end_with_0_8() {
    assert_eq!(
        SUPPORTED_VERSIONS,
        ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]
    );
    assert_eq!(LATEST_VERSION, "0.8");
    assert_eq!(ContractVersion::latest().as_str(), "0.8");
    assert!(version("0.8").is_supported());
    assert!(!version("0.9").is_supported());
    assert!(!version("99.0").is_supported());
}

#[test]
fn pg3_operations_gate_literals_for_0_1_to_0_7_and_the_twelve_names_at_0_8() {
    // The values for 0.1 to 0.7 are written out from `version.rs` at a54f9f4.
    let expected: [(&str, &[Operation]); 7] = [
        ("0.1", &[Operation::Grid]),
        (
            "0.2",
            &[Operation::Grid, Operation::Resolve, Operation::Reexpress],
        ),
        (
            "0.3",
            &[
                Operation::Grid,
                Operation::Resolve,
                Operation::Reexpress,
                Operation::Locate,
                Operation::Offset,
            ],
        ),
        ("0.4", &TWELVE[..10]),
        ("0.5", &TWELVE[..10]),
        ("0.6", &TWELVE[..10]),
        ("0.7", &TWELVE[..10]),
    ];
    for (text, operations) in expected {
        assert_eq!(version(text).operations(), operations, "{text}");
    }
    assert_eq!(version("0.8").operations(), TWELVE.as_slice());
    assert_eq!(version("0.8").operations(), Operation::ALL_0_8.as_slice());
    // A version this build does not support defines none.
    assert!(version("0.9").operations().is_empty());
}

#[test]
fn pg3_tempo_forms_gate_is_decimal_only_before_0_5_and_ratio_from_0_5_to_0_8() {
    let expected = [
        ("0.1", TempoForms::DecimalOnly),
        ("0.2", TempoForms::DecimalOnly),
        ("0.3", TempoForms::DecimalOnly),
        ("0.4", TempoForms::DecimalOnly),
        ("0.5", TempoForms::DecimalOrRatio),
        ("0.6", TempoForms::DecimalOrRatio),
        ("0.7", TempoForms::DecimalOrRatio),
        ("0.8", TempoForms::DecimalOrRatio),
    ];
    for (text, forms) in expected {
        assert_eq!(version(text).tempo_forms(), forms, "{text}");
    }
}

#[test]
fn pg3_position_domain_gate_is_signed_from_0_6_to_0_8() {
    let expected = [
        ("0.1", PositionDomain::NonNegative),
        ("0.2", PositionDomain::NonNegative),
        ("0.3", PositionDomain::NonNegative),
        ("0.4", PositionDomain::NonNegative),
        ("0.5", PositionDomain::NonNegative),
        ("0.6", PositionDomain::Signed),
        ("0.7", PositionDomain::Signed),
        ("0.8", PositionDomain::Signed),
    ];
    for (text, domain) in expected {
        assert_eq!(version(text).position_domain(), domain, "{text}");
    }
}

#[test]
fn pg3_timeline_changes_gate_is_on_at_0_7_and_0_8_only() {
    let expected = [
        ("0.1", false),
        ("0.2", false),
        ("0.3", false),
        ("0.4", false),
        ("0.5", false),
        ("0.6", false),
        ("0.7", true),
        ("0.8", true),
    ];
    for (text, allowed) in expected {
        assert_eq!(version(text).timeline_changes(), allowed, "{text}");
    }
}

#[test]
fn pg3_an_unsupported_version_lists_the_eight_versions() {
    let expected = r#"{"kind":"error","version":"0.1","requestedVersion":"0.9","code":"unsupported-version","message":"Contract version 0.9 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#;
    assert_eq!(encode_error(&error_of(r#"{"version":"0.9"}"#)), expected);
}

// ---------------------------------------------------------------------------
// PG2: version 0.1 pinned apart
// ---------------------------------------------------------------------------

#[test]
fn pg2_at_0_1_operation_is_an_unknown_field_even_as_pulses_or_pulse_count() {
    let expected = r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"unknown-field","message":"The request has a field this version does not define: operation."}"#;
    // The exact error a 0.1 request gets for any `operation`, `grid` included.
    for value in [
        r#""pulses""#,
        r#""pulse-count""#,
        r#""grid""#,
        r#""frobnicate""#,
        "1",
        "null",
    ] {
        let documents = [
            format!(
                r#"{{"version":"0.1","operation":{value},{TIMELINE},"startBar":1,"barCount":1,"divisions":[5,6]}}"#
            ),
            format!(
                r#"{{"version":"0.1",{TIMELINE},"startBar":1,"barCount":1,"divisions":[5,6],"operation":{value}}}"#
            ),
            req_at_0_1(value),
        ];
        for text in documents {
            assert_eq!(encode_error(&error_of(&text)), expected, "{value}: {text}");
        }
    }
}

/// The members of a pulse request at version 0.1, `operation` first so that it
/// is the first unknown name in document order.
fn req_at_0_1(value: &str) -> String {
    format!(
        r#"{{"version":"0.1","operation":{value},{TIMELINE},"cycleLength":{THREE_EIGHTHS},"anchor":{ORIGIN},"window":{WINDOW}}}"#
    )
}

// ---------------------------------------------------------------------------
// PG1 at the decoder: 0.2 to 0.7 refuse the new names like any unknown name
// ---------------------------------------------------------------------------

#[test]
fn pg1_pulses_and_pulse_count_at_0_2_to_0_7_are_refused_like_frobnicate() {
    let messages = [
        ("0.2", THREE_NAMES),
        ("0.3", FIVE_NAMES),
        ("0.4", TEN_NAMES),
        ("0.5", TEN_NAMES),
        ("0.6", TEN_NAMES),
        ("0.7", TEN_NAMES),
    ];
    for (text, names) in messages {
        let at = |operation: &str| {
            let request = Req {
                version: text,
                ..req()
            };
            error_of(&request.text(operation))
        };
        let other = at("frobnicate");
        assert_eq!(brief(&other), "invalid-field operation allowed-value");
        assert_eq!(other.message, names, "{text}");
        assert_eq!(other.version, text);
        for name in ["pulses", "pulse-count"] {
            let error = at(name);
            assert_eq!(error, other, "{text} {name}");
            assert_eq!(encode_error(&error), encode_error(&other), "{text} {name}");
        }
    }
}

#[test]
fn pg1_the_refusal_does_not_depend_on_the_rest_of_the_request() {
    // The name is judged at step 3b, before any other member is read.
    for name in ["pulses", "pulse-count"] {
        let bare = format!(r#"{{"version":"0.7","operation":"{name}"}}"#);
        let other = r#"{"version":"0.7","operation":"frobnicate"}"#;
        assert_eq!(error_of(&bare), error_of(other), "{name}");
        let with_changes = Req {
            version: "0.7",
            changes: Some(ENTRIES),
            ..req()
        };
        assert_eq!(
            brief(&error_of(&with_changes.text(name))),
            "invalid-field operation allowed-value",
            "{name}"
        );
    }
}

// ---------------------------------------------------------------------------
// PG6 and the 0.8 operation set at the decoder
// ---------------------------------------------------------------------------

#[test]
fn pg6_at_0_8_a_request_with_no_operation_decodes_as_the_grid() {
    let grid = r#""startBar":1,"barCount":1,"divisions":[5,6]"#;
    let omitted = format!(r#"{{"version":"0.8",{TIMELINE},{grid}}}"#);
    let named = format!(r#"{{"version":"0.8","operation":"grid",{TIMELINE},{grid}}}"#);
    let (Ok(AnyRequest::Grid(omitted)), Ok(AnyRequest::Grid(named))) = (
        decode_any_request(omitted.as_bytes()),
        decode_any_request(named.as_bytes()),
    ) else {
        panic!("both decode as the grid");
    };
    assert_eq!(omitted, named);
    assert_eq!(omitted.version.as_str(), "0.8");
}

#[test]
fn at_0_8_an_operation_that_is_not_text_is_wrong_type() {
    for (value, sent) in [("1", "a number"), ("null", "nothing"), ("[]", "a list")] {
        let text = format!(
            r#"{{"version":"0.8","operation":{value},{TIMELINE},"startBar":1,"barCount":1,"divisions":[]}}"#
        );
        let error = error_of(&text);
        assert_eq!(
            brief(&error),
            "invalid-field operation wrong-type",
            "{value}"
        );
        assert_eq!(
            error.message,
            format!("Operation must be text, not {sent}."),
            "{value}"
        );
    }
}

#[test]
fn at_0_8_an_unknown_operation_names_the_twelve() {
    let error = error_of(&req().text("frobnicate"));
    assert_eq!(brief(&error), "invalid-field operation allowed-value");
    assert_eq!(error.message, TWELVE_NAMES);
    assert_eq!(error.version, "0.8");
}

#[test]
fn at_0_8_the_ten_existing_operations_still_decode_as_before() {
    let tail = [
        (
            Operation::Grid,
            r#""startBar":1,"barCount":1,"divisions":[]"#,
        ),
        (
            Operation::Window,
            r#""window":{"firstFrame":"0","endFrameExclusive":"4800"},"divisions":[5]"#,
        ),
        (
            Operation::Count,
            r#""window":{"firstFrame":"0","endFrameExclusive":"4800"},"divisions":[5]"#,
        ),
        (
            Operation::Phase,
            r#""cycleLength":{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"},"points":[]"#,
        ),
    ];
    for (operation, members) in tail {
        let text = format!(
            r#"{{"version":"0.8","operation":"{}",{TIMELINE},{members}}}"#,
            operation.as_str()
        );
        assert!(
            decode_any_request(text.as_bytes()).is_ok(),
            "{}",
            operation.as_str()
        );
    }
}

// ---------------------------------------------------------------------------
// The two request shapes
// ---------------------------------------------------------------------------

#[test]
fn a_pulses_request_decodes_into_the_contract_struct_with_the_anchor_omitted_as_none() {
    // The PT1 request of the design, section 3, with `anchor` left out.
    let request = pulses_of(
        &Req {
            anchor: None,
            ..req()
        }
        .text("pulses"),
    );
    assert_eq!(request.version.as_str(), "0.8");
    assert_eq!(request.tempo.value, "120");
    assert_eq!(request.meter.numerator, whole(4));
    assert_eq!(request.meter.denominator, whole(4));
    assert_eq!(request.beat_grouping.len(), 4);
    assert_eq!(request.sample_rate, whole(48_000));
    assert!(request.changes.is_empty());
    assert_eq!(
        request.cycle_length,
        CycleLengthInput {
            amount: fraction_input("3", "8"),
            unit: "whole-notes".to_owned(),
        }
    );
    assert_eq!(
        request.anchor, None,
        "omitted means bar 1, span 1, fraction 0"
    );
    assert_eq!(
        request.window,
        WindowSpec {
            first_frame: signed_exact("0"),
            end_frame_exclusive: signed_exact("144000"),
        }
    );
    assert_eq!(request.assign, None);
    assert_eq!(request.frame_rounding, None);
}

#[test]
fn a_pulse_count_request_decodes_into_the_contract_struct() {
    let request = pulse_count_of(
        &Req {
            anchor: None,
            assign: Some(r#""nearest-frame""#),
            ..req()
        }
        .text("pulse-count"),
    );
    assert_eq!(request.version.as_str(), "0.8");
    assert_eq!(request.sample_rate, whole(48_000));
    assert_eq!(
        request.cycle_length,
        CycleLengthInput {
            amount: fraction_input("3", "8"),
            unit: "whole-notes".to_owned(),
        }
    );
    assert_eq!(request.anchor, None);
    assert_eq!(request.assign.as_deref(), Some("nearest-frame"));
}

#[test]
fn a_coordinate_anchor_decodes_as_supplied() {
    let request = pulses_of(&req().text("pulses"));
    assert_eq!(
        request.anchor,
        Some(InstantInput::Coordinate(CoordinateInput {
            bar: whole(1),
            span: whole(1),
            fraction: fraction_input("0", "1"),
        }))
    );
}

#[test]
fn a_frame_or_seconds_anchor_decodes_with_its_sign_kept() {
    let frame = Req {
        anchor: Some(r#"{"frame":"-5","remainder":{"numerator":"1","denominator":"2"}}"#),
        ..req()
    };
    assert_eq!(
        pulses_of(&frame.text("pulses")).anchor,
        Some(InstantInput::Frame {
            frame: signed_exact("-5"),
            remainder: Some(fraction_input("1", "2")),
        })
    );
    let seconds = Req {
        anchor: Some(r#"{"seconds":{"numerator":"-3","denominator":"2"}}"#),
        ..req()
    };
    assert_eq!(
        pulse_count_of(&seconds.text("pulse-count")).anchor,
        Some(InstantInput::Seconds(SignedFractionInput {
            numerator: signed_exact("-3"),
            denominator: exact("2"),
        }))
    );
}

#[test]
fn frame_rounding_and_assign_decode_for_pulses_as_supplied_values_are_judged_later() {
    let request = pulses_of(
        &Req {
            assign: Some(r#""nearest-frame""#),
            frame_rounding: Some(r#""nearest""#),
            ..req()
        }
        .text("pulses"),
    );
    assert_eq!(request.assign.as_deref(), Some("nearest-frame"));
    assert_eq!(request.frame_rounding.as_deref(), Some("nearest"));
    // A text that is not one of the allowed values still decodes: step 6 judges it.
    let odd = pulses_of(
        &Req {
            assign: Some(r#""sometime""#),
            frame_rounding: Some(r#""bogus""#),
            ..req()
        }
        .text("pulses"),
    );
    assert_eq!(odd.assign.as_deref(), Some("sometime"));
    assert_eq!(odd.frame_rounding.as_deref(), Some("bogus"));
}

#[test]
fn a_decoded_cycle_length_keeps_a_unit_that_is_text_and_its_written_digits() {
    let request = pulse_count_of(
        &Req {
            cycle: r#"{"amount":{"numerator":"0","denominator":"0"},"unit":"beats"}"#,
            ..req()
        }
        .text("pulse-count"),
    );
    assert_eq!(request.cycle_length.unit, "beats");
    assert_eq!(request.cycle_length.amount, fraction_input("0", "0"));
}

#[test]
fn changes_decode_at_0_8_for_both_operations() {
    let request = Req {
        changes: Some(ENTRIES),
        ..req()
    };
    let pulses = pulses_of(&request.text("pulses"));
    assert_eq!(pulses.changes.len(), 1);
    assert_eq!(pulses.changes[0].bar, whole(3));
    assert_eq!(pulses.changes[0].tempo.value, "90");
    assert_eq!(pulses.changes[0].meter.numerator, whole(7));
    assert_eq!(pulses.changes[0].beat_grouping.len(), 3);
    assert_eq!(
        pulse_count_of(&request.text("pulse-count")).changes.len(),
        1
    );
}

#[test]
fn a_ratio_tempo_and_a_negative_window_decode_at_0_8() {
    let text = req()
        .text("pulses")
        .replace(r#""tempo":{"value":"120""#, r#""tempo":{"value":"400/3""#);
    let text = text.replace(r#""firstFrame":"0""#, r#""firstFrame":"-96000""#);
    let request = pulses_of(&text);
    assert_eq!(request.tempo.value, "400/3");
    assert_eq!(request.window.first_frame, signed_exact("-96000"));
}

#[test]
fn divisions_are_an_unknown_field_in_both_operations() {
    for operation in ["pulses", "pulse-count"] {
        let request = Req {
            tail: r#","divisions":[5,6]"#,
            ..req()
        };
        assert_eq!(
            brief(&error_of(&request.text(operation))),
            "invalid-field divisions unknown-field",
            "{operation}"
        );
    }
}

#[test]
fn frame_rounding_is_an_unknown_field_in_pulse_count_only() {
    let request = Req {
        frame_rounding: Some(r#""nearest""#),
        ..req()
    };
    assert_eq!(
        brief(&error_of(&request.text("pulse-count"))),
        "invalid-field frameRounding unknown-field"
    );
    assert!(decode_any_request(request.text("pulses").as_bytes()).is_ok());
}

#[test]
fn unknown_fields_are_found_in_their_own_paths() {
    let cases = [
        (
            Req {
                tail: r#","foo":1"#,
                ..req()
            },
            "foo",
        ),
        (
            Req {
                window: r#"{"firstFrame":"0","endFrameExclusive":"144000","extra":1}"#,
                ..req()
            },
            "window.extra",
        ),
        (
            Req {
                cycle: r#"{"amount":{"numerator":"3","denominator":"8","extra":1},"unit":"bars"}"#,
                ..req()
            },
            "cycleLength.amount.extra",
        ),
        (
            Req {
                anchor: Some(r#"{"frame":"0","extra":1}"#),
                ..req()
            },
            "anchor.extra",
        ),
    ];
    for (request, field) in cases {
        for operation in ["pulses", "pulse-count"] {
            let error = error_of(&request.text(operation));
            assert_eq!(
                brief(&error),
                format!("invalid-field {field} unknown-field"),
                "{operation}"
            );
        }
    }
}

#[test]
fn the_window_is_required_before_the_cycle_length_and_the_anchor_is_optional() {
    for operation in ["pulses", "pulse-count"] {
        let neither = format!(r#"{{"version":"0.8","operation":"{operation}",{TIMELINE}}}"#);
        assert_eq!(
            brief(&error_of(&neither)),
            "invalid-field window required",
            "{operation}"
        );
        let no_cycle = format!(
            r#"{{"version":"0.8","operation":"{operation}",{TIMELINE},"window":{WINDOW}}}"#
        );
        assert_eq!(
            brief(&error_of(&no_cycle)),
            "invalid-field cycleLength required",
            "{operation}"
        );
        let no_anchor = format!(
            r#"{{"version":"0.8","operation":"{operation}",{TIMELINE},"window":{WINDOW},"cycleLength":{THREE_EIGHTHS}}}"#
        );
        assert!(
            decode_any_request(no_anchor.as_bytes()).is_ok(),
            "{operation}"
        );
    }
}

#[test]
fn shape_faults_of_the_cycle_length_the_anchor_and_assign_are_found_at_their_paths() {
    let cases = [
        (
            Req {
                cycle: r#"{"amount":{"numerator":"-3","denominator":"8"},"unit":"bars"}"#,
                ..req()
            },
            "invalid-field cycleLength.amount.numerator decimal-text",
        ),
        (
            Req {
                cycle: r#"{"amount":{"numerator":"3","denominator":"8"}}"#,
                ..req()
            },
            "invalid-field cycleLength.unit required",
        ),
        (
            Req {
                anchor: Some("{}"),
                ..req()
            },
            "invalid-field anchor item-form",
        ),
        (
            Req {
                assign: Some("5"),
                ..req()
            },
            "invalid-field assign wrong-type",
        ),
        (
            Req {
                window: r#"{"firstFrame":"0"}"#,
                ..req()
            },
            "invalid-field window.endFrameExclusive required",
        ),
    ];
    for (request, expected) in cases {
        for operation in ["pulses", "pulse-count"] {
            assert_eq!(
                brief(&error_of(&request.text(operation))),
                expected,
                "{operation}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// A2-D11: the order of unknown names (step 4) and shape (step 5), PV1 to PV11
// ---------------------------------------------------------------------------

const TWO_FORMS: &str = r#"{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"frame":"0"}"#;
const WITH_EXTRA_WINDOW: &str = r#"{"firstFrame":"0","endFrameExclusive":"144000","extra":1}"#;
const WITH_EXTRA_CYCLE: &str =
    r#"{"amount":{"numerator":"3","denominator":"8"},"unit":"whole-notes","extra":1}"#;
const WITH_EXTRA_ANCHOR: &str =
    r#"{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"extra":1}"#;
const NUMBER_FIRST_FRAME: &str = r#"{"firstFrame":0,"endFrameExclusive":"144000"}"#;
const NUMBER_UNIT: &str = r#"{"amount":{"numerator":"3","denominator":"8"},"unit":5}"#;
const ENTRY_WITH_UNKNOWN_MEMBER: &str = r#"[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"zzz":1}]"#;
const ENTRY_AT_BAR_1: &str = r#"[{"at":{"bar":1},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;

/// One row of the order table: the request, then the error each operation gives.
struct Row {
    id: &'static str,
    request: Req,
    pulses: &'static str,
    count: &'static str,
}

fn rows() -> Vec<Row> {
    let same = |id, request, expected| Row {
        id,
        request,
        pulses: expected,
        count: expected,
    };
    vec![
        same(
            "PV1",
            Req {
                window: WITH_EXTRA_WINDOW,
                tail: r#","foo":1"#,
                ..req()
            },
            "invalid-field foo unknown-field",
        ),
        same(
            "PV2",
            Req {
                window: WITH_EXTRA_WINDOW,
                cycle: WITH_EXTRA_CYCLE,
                anchor: Some(WITH_EXTRA_ANCHOR),
                ..req()
            },
            "invalid-field window.extra unknown-field",
        ),
        same(
            "PV3",
            Req {
                cycle: WITH_EXTRA_CYCLE,
                anchor: Some(WITH_EXTRA_ANCHOR),
                ..req()
            },
            "invalid-field cycleLength.extra unknown-field",
        ),
        same(
            "PV4",
            Req {
                cycle: WITH_EXTRA_CYCLE,
                window: NUMBER_FIRST_FRAME,
                ..req()
            },
            "invalid-field cycleLength.extra unknown-field",
        ),
        same(
            "PV5",
            Req {
                sample_rate: r#""48000""#,
                tail: r#","divisions":[1]"#,
                ..req()
            },
            "invalid-field divisions unknown-field",
        ),
        Row {
            id: "PV6",
            request: Req {
                frame_rounding: Some(r#""nearest""#),
                window: WITH_EXTRA_WINDOW,
                ..req()
            },
            pulses: "invalid-field window.extra unknown-field",
            count: "invalid-field frameRounding unknown-field",
        },
        same(
            "PV7",
            Req {
                sample_rate: r#""48000""#,
                changes: Some(ENTRY_WITH_UNKNOWN_MEMBER),
                ..req()
            },
            "invalid-field sampleRate wrong-type",
        ),
        same(
            "PV8",
            Req {
                changes: Some(ENTRY_AT_BAR_1),
                window: NUMBER_FIRST_FRAME,
                ..req()
            },
            "invalid-field changes[0].at.bar allowed-range",
        ),
        same(
            "PV9",
            Req {
                window: NUMBER_FIRST_FRAME,
                cycle: NUMBER_UNIT,
                ..req()
            },
            "invalid-field window.firstFrame wrong-type",
        ),
        same(
            "PV10",
            Req {
                cycle: NUMBER_UNIT,
                anchor: Some(TWO_FORMS),
                ..req()
            },
            "invalid-field cycleLength.unit wrong-type",
        ),
        same(
            "PV11",
            Req {
                anchor: Some(TWO_FORMS),
                assign: Some("5"),
                ..req()
            },
            "invalid-field anchor item-form",
        ),
    ]
}

#[test]
fn pv1_to_pv11_the_decoder_orders_unknown_names_then_shape_for_both_operations() {
    for row in rows() {
        for (operation, expected) in [("pulses", row.pulses), ("pulse-count", row.count)] {
            let error = error_of(&row.request.text(operation));
            assert_eq!(brief(&error), expected, "{} {operation}", row.id);
            assert_eq!(
                error.code,
                ErrorCode::InvalidField,
                "{} {operation}",
                row.id
            );
            assert_eq!(error.version, "0.8", "{} {operation}", row.id);
        }
    }
}

#[test]
fn pv_a_window_shape_fault_beats_a_cycle_length_and_an_anchor_shape_fault_in_that_order() {
    // The field order is window, cycleLength, anchor, assign, frameRounding.
    let all_bad = Req {
        window: NUMBER_FIRST_FRAME,
        cycle: NUMBER_UNIT,
        anchor: Some(TWO_FORMS),
        assign: Some("5"),
        frame_rounding: Some("5"),
        ..req()
    };
    let no_window_fault = Req {
        window: WINDOW,
        ..all_bad
    };
    let no_cycle_fault = Req {
        cycle: THREE_EIGHTHS,
        ..no_window_fault
    };
    let no_anchor_fault = Req {
        anchor: Some(ORIGIN),
        ..no_cycle_fault
    };
    let no_assign_fault = Req {
        assign: None,
        ..no_anchor_fault
    };
    let expected = [
        (&all_bad, "invalid-field window.firstFrame wrong-type"),
        (
            &no_window_fault,
            "invalid-field cycleLength.unit wrong-type",
        ),
        (&no_cycle_fault, "invalid-field anchor item-form"),
        (&no_anchor_fault, "invalid-field assign wrong-type"),
        (&no_assign_fault, "invalid-field frameRounding wrong-type"),
    ];
    for (request, expected) in expected {
        assert_eq!(brief(&error_of(&request.text("pulses"))), expected);
    }
}

// ---------------------------------------------------------------------------
// The two results: encode, decode and the round trip
// ---------------------------------------------------------------------------

/// The PT1 answer of the design, section 3 (the window [0, 144,000)).
const PT1_ANSWER: &str = r#"{"kind":"pulses-result","version":"0.8","window":{"firstFrame":"0","endFrameExclusive":"144000","frameCount":"144000"},"positions":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"0","denominator":"1"},"frames":["0"],"cycle":"0"},{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"36000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"4"},"frames":["36000"],"cycle":"1"},{"coordinate":{"bar":1,"span":4,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"72000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"2"},"frames":["72000"],"cycle":"2"},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"108000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"9","denominator":"4"},"frames":["108000"],"cycle":"3"}]}"#;

fn pulses_result_of(text: &str) -> PulsesResult {
    match decode_answer(text) {
        Ok(AnswerOutcome::Answer(Answer::Pulses(result))) => result,
        other => panic!("expected a pulses result, got {other:?}"),
    }
}

#[test]
fn the_pt1_answer_decodes_and_encodes_back_byte_for_byte() {
    let result = pulses_result_of(PT1_ANSWER);
    assert_eq!(result.version, "0.8");
    assert_eq!(
        result.window,
        WindowBounds {
            first_frame: "0".to_owned(),
            end_frame_exclusive: "144000".to_owned(),
            frame_count: "144000".to_owned(),
        }
    );
    assert_eq!(result.positions.len(), 4);
    let second = &result.positions[1];
    assert_eq!(second.coordinate.bar, 1);
    assert_eq!(second.coordinate.span, 2);
    assert_eq!(second.coordinate.fraction, fraction("1", "2"));
    assert_eq!(second.time.frame, "36000");
    assert_eq!(second.time.remainder, fraction("0", "1"));
    assert_eq!(second.elapsed_seconds, fraction("3", "4"));
    assert_eq!(second.frames, ["36000"]);
    assert_eq!(second.nearest_frame, None);
    assert_eq!(second.cycle, "1");
    assert_eq!(encode_answer(&Answer::Pulses(result)), PT1_ANSWER);
}

#[test]
fn a_position_with_a_nearest_frame_and_a_negative_cycle_round_trips_in_the_design_order() {
    // PX2's pulse -1: a half frame before frame 0, in bar 0, nearest frame 0.
    let result = PulsesResult {
        version: "0.8".to_owned(),
        window: WindowBounds {
            first_frame: "0".to_owned(),
            end_frame_exclusive: "2".to_owned(),
            frame_count: "2".to_owned(),
        },
        positions: vec![PulsePosition {
            coordinate: MusicalCoordinate {
                bar: 0,
                span: 4,
                fraction: fraction("47999", "48000"),
            },
            time: FramePosition {
                frame: "-1".to_owned(),
                remainder: fraction("1", "2"),
            },
            elapsed_seconds: fraction("-1", "96000"),
            frames: vec!["-1".to_owned(), "0".to_owned()],
            nearest_frame: Some("0".to_owned()),
            cycle: "-1".to_owned(),
        }],
    };
    let expected = r#"{"kind":"pulses-result","version":"0.8","window":{"firstFrame":"0","endFrameExclusive":"2","frameCount":"2"},"positions":[{"coordinate":{"bar":0,"span":4,"fraction":{"numerator":"47999","denominator":"48000"}},"time":{"frame":"-1","remainder":{"numerator":"1","denominator":"2"}},"elapsedSeconds":{"numerator":"-1","denominator":"96000"},"frames":["-1","0"],"nearestFrame":"0","cycle":"-1"}]}"#;
    let text = encode_answer(&Answer::Pulses(result.clone()));
    assert_eq!(text, expected);
    assert_eq!(pulses_result_of(&text), result);
}

#[test]
fn an_empty_pulses_result_round_trips_with_empty_positions() {
    let text = r#"{"kind":"pulses-result","version":"0.8","window":{"firstFrame":"5","endFrameExclusive":"5","frameCount":"0"},"positions":[]}"#;
    let result = pulses_result_of(text);
    assert!(result.positions.is_empty());
    assert_eq!(encode_answer(&Answer::Pulses(result)), text);
}

#[test]
fn a_pulses_position_has_no_divisions_and_the_result_has_no_unavailable_spans() {
    let text = encode_answer(&Answer::Pulses(pulses_result_of(PT1_ANSWER)));
    assert!(!text.contains("divisions"));
    assert!(!text.contains("unavailableSpans"));
}

#[test]
fn a_pulse_count_result_round_trips_and_its_count_is_text() {
    let text = r#"{"kind":"pulse-count-result","version":"0.8","window":{"firstFrame":"0","endFrameExclusive":"96960000000","frameCount":"96960000000"},"count":"96960000000"}"#;
    let Ok(AnswerOutcome::Answer(Answer::PulseCount(result))) = decode_answer(text) else {
        panic!("expected a pulse-count result");
    };
    assert_eq!(
        result,
        PulseCountResult {
            version: "0.8".to_owned(),
            window: WindowBounds {
                first_frame: "0".to_owned(),
                end_frame_exclusive: "96960000000".to_owned(),
                frame_count: "96960000000".to_owned(),
            },
            count: "96960000000".to_owned(),
        }
    );
    assert_eq!(encode_answer(&Answer::PulseCount(result)), text);
}

#[test]
fn a_result_missing_its_positions_or_its_count_is_refused() {
    assert!(decode_answer(r#"{"kind":"pulses-result","version":"0.8"}"#).is_err());
    assert!(decode_answer(r#"{"kind":"pulse-count-result","version":"0.8"}"#).is_err());
}

// ---------------------------------------------------------------------------
// The limit
// ---------------------------------------------------------------------------

#[test]
fn the_pulses_limit_is_10000() {
    assert_eq!(limits::PULSES, 10_000);
}
