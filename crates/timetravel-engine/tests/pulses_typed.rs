//! Contract 0.8, `pulses` and `pulse-count`: the typed Rust entries
//! (`answer_pulses_typed`, `answer_pulse_count_typed`) and the decoded entries
//! (`answer_pulses`, `answer_pulse_count`).
//!
//! Written before the behaviour (commit C1, the red state): the typed requests
//! and the entry points do not exist yet, so this file does not compile until the
//! engine has them. The expected values are the literals of the acceptance
//! cases of `pulses.rs` (PT1, PT2, PT8, PX2: printed by the independent exact
//! model `pulse_oracle.py`), the order of refusals of the design (section 7) and
//! the gate tests PG5; none is computed with the code under test.
//!
//! A pulse is one row: `cycle`, the frame and the remainder of its exact time,
//! the coordinate (bar, span, fraction), `elapsedSeconds`, the `frames` list and
//! the nearest frame (`""` when the answer carries none).

use timetravel_contract::{
    Answer, AnyRequest, Assign, ContractError, DurationUnit, ErrorCode, PulseCountResult,
    PulsesResult, decode_any_request, encode_answer,
};
use timetravel_engine::api::{
    TypedChange, TypedCoordinate, TypedCycleLength, TypedFraction, TypedInstant, TypedMeter,
    TypedPulseCountRequest, TypedPulsesRequest, TypedTempo, TypedWindow, answer_any_encoded,
    answer_pulse_count, answer_pulse_count_typed, answer_pulses, answer_pulses_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

type P = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i64,
    u64,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static str,
);

// ---------------------------------------------------------------------------
// The typed requests
// ---------------------------------------------------------------------------

fn tempo(value: &str) -> TypedTempo {
    TypedTempo {
        value: value.to_owned(),
        note: CountedNote::Quarter,
        dotted: false,
    }
}

fn meter(numerator: u64, denominator: u64) -> TypedMeter {
    TypedMeter {
        numerator,
        denominator,
    }
}

fn change(bar: i64, value: &str, meter_of: (u64, u64), grouping: &[u64]) -> TypedChange {
    TypedChange {
        bar,
        tempo: tempo(value),
        meter: meter(meter_of.0, meter_of.1),
        beat_grouping: grouping.to_vec(),
    }
}

fn coordinate(bar: i64, span: u64, numerator: u128, denominator: u128) -> TypedInstant {
    TypedInstant::Coordinate(TypedCoordinate {
        bar,
        span,
        fraction: TypedFraction {
            numerator,
            denominator,
        },
    })
}

fn cycle(numerator: u128, denominator: u128, unit: DurationUnit) -> TypedCycleLength {
    TypedCycleLength {
        amount: TypedFraction {
            numerator,
            denominator,
        },
        unit,
    }
}

fn window(first_frame: i128, end_frame_exclusive: i128) -> TypedWindow {
    TypedWindow {
        first_frame,
        end_frame_exclusive,
    }
}

/// PT1: 120 BPM 4/4 grouped 1+1+1+1, 48 kHz, 3/8 whole notes, anchor (1, 1, 0),
/// window [0, 288,000), by time. Every field is named: a typed request has no
/// default, the anchor included.
fn pt1(version: &str) -> TypedPulsesRequest {
    TypedPulsesRequest {
        version: version.to_owned(),
        tempo: tempo("120"),
        meter: meter(4, 4),
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        changes: Vec::new(),
        cycle_length: cycle(3, 8, DurationUnit::WholeNotes),
        anchor: coordinate(1, 1, 0, 1),
        window: window(0, 288_000),
        assign: Assign::Time,
        frame_rounding: FrameRounding::Off,
    }
}

fn pt1_count(version: &str) -> TypedPulseCountRequest {
    TypedPulseCountRequest {
        version: version.to_owned(),
        tempo: tempo("120"),
        meter: meter(4, 4),
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        changes: Vec::new(),
        cycle_length: cycle(3, 8, DurationUnit::WholeNotes),
        anchor: coordinate(1, 1, 0, 1),
        window: window(0, 288_000),
        assign: Assign::Time,
    }
}

/// The wire text of PT1 at `version`, with `changes` and `anchor` as given.
fn pt1_wire(operation: &str, version: &str, changes: &str, anchor: &str) -> String {
    format!(
        r#"{{"version":"{version}","operation":"{operation}","tempo":{{"value":"120","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":48000{changes},"cycleLength":{{"amount":{{"numerator":"3","denominator":"8"}},"unit":"whole-notes"}}{anchor},"window":{{"firstFrame":"0","endFrameExclusive":"288000"}}}}"#
    )
}

const ANCHOR_BAR1: &str =
    r#","anchor":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}"#;
const CHANGES_ONE: &str = r#","changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;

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

fn pulses(request: &TypedPulsesRequest) -> PulsesResult {
    answer_pulses_typed(request).unwrap_or_else(|error| {
        panic!(
            "{request:?}\n-> an error: {} {}",
            brief(&error),
            error.message
        )
    })
}

fn pulse_count(request: &TypedPulseCountRequest) -> PulseCountResult {
    answer_pulse_count_typed(request).unwrap_or_else(|error| {
        panic!(
            "{request:?}\n-> an error: {} {}",
            brief(&error),
            error.message
        )
    })
}

/// The positions of `result` are exactly the rows, field by field.
fn assert_rows(result: &PulsesResult, rows: &[P]) {
    assert_eq!(result.positions.len(), rows.len(), "the number of pulses");
    for (position, row) in result.positions.iter().zip(rows) {
        let (k, frame, rn, rd, bar, span, fnum, fden, sn, sd, frames, nearest) = *row;
        let at = format!("cycle {k}");
        assert_eq!(position.cycle, k, "{at}");
        assert_eq!(position.time.frame, frame, "{at}");
        assert_eq!(position.time.remainder.numerator, rn, "{at}");
        assert_eq!(position.time.remainder.denominator, rd, "{at}");
        assert_eq!(position.coordinate.bar, bar, "{at}");
        assert_eq!(position.coordinate.span, span, "{at}");
        assert_eq!(position.coordinate.fraction.numerator, fnum, "{at}");
        assert_eq!(position.coordinate.fraction.denominator, fden, "{at}");
        assert_eq!(position.elapsed_seconds.numerator, sn, "{at}");
        assert_eq!(position.elapsed_seconds.denominator, sd, "{at}");
        assert_eq!(position.frames, frames, "{at}");
        let expected = (!nearest.is_empty()).then(|| nearest.to_owned());
        assert_eq!(position.nearest_frame, expected, "{at}");
    }
}

// The same literals as the acceptance cases of `pulses.rs`.
#[rustfmt::skip]
const PT1: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "36000", "0", "1", 1, 2, "1", "2", "3", "4", &["36000"], ""),
    ("2", "72000", "0", "1", 1, 4, "0", "1", "3", "2", &["72000"], ""),
    ("3", "108000", "0", "1", 2, 1, "1", "2", "9", "4", &["108000"], ""),
    ("4", "144000", "0", "1", 2, 3, "0", "1", "3", "1", &["144000"], ""),
    ("5", "180000", "0", "1", 2, 4, "1", "2", "15", "4", &["180000"], ""),
    ("6", "216000", "0", "1", 3, 2, "0", "1", "9", "2", &["216000"], ""),
    ("7", "252000", "0", "1", 3, 3, "1", "2", "21", "4", &["252000"], ""),
];
#[rustfmt::skip]
const PT2: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "36000", "0", "1", 1, 2, "1", "2", "3", "4", &["36000"], ""),
    ("2", "72000", "0", "1", 1, 4, "0", "1", "3", "2", &["72000"], ""),
    ("3", "108000", "0", "1", 2, 1, "1", "2", "9", "4", &["108000"], ""),
    ("4", "144000", "0", "1", 2, 3, "0", "1", "3", "1", &["144000"], ""),
    ("5", "180000", "0", "1", 2, 4, "1", "2", "15", "4", &["180000"], ""),
    ("6", "224000", "0", "1", 3, 2, "0", "1", "14", "3", &["224000"], ""),
    ("7", "272000", "0", "1", 3, 3, "1", "3", "17", "3", &["272000"], ""),
    ("8", "320000", "0", "1", 4, 1, "1", "2", "20", "3", &["320000"], ""),
];
#[rustfmt::skip]
const PT8: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "30857", "1", "7", 1, 1, "3", "4", "9", "14", &["30857", "30858"], ""),
    ("2", "61714", "2", "7", 1, 2, "1", "2", "9", "7", &["61714", "61715"], ""),
    ("3", "92571", "3", "7", 2, 1, "1", "4", "27", "14", &["92571", "92572"], ""),
    ("4", "123428", "4", "7", 2, 2, "0", "1", "18", "7", &["123428", "123429"], ""),
    ("5", "154285", "5", "7", 2, 2, "3", "4", "45", "14", &["154285", "154286"], ""),
    ("6", "196571", "3", "7", 3, 1, "2", "3", "86", "21", &["196571", "196572"], ""),
    ("7", "244571", "3", "7", 3, 3, "0", "1", "107", "21", &["244571", "244572"], ""),
    ("8", "292571", "3", "7", 4, 1, "1", "3", "128", "21", &["292571", "292572"], ""),
];
#[rustfmt::skip]
const PX2: &[P] = &[
    ("-1", "-1", "1", "2", 0, 4, "47999", "48000", "-1", "96000", &["-1", "0"], "0"),
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], "0"),
    ("1", "0", "1", "2", 1, 1, "1", "48000", "1", "96000", &["0", "1"], "1"),
    ("2", "1", "0", "1", 1, 1, "1", "24000", "1", "48000", &["1"], "1"),
];

// ---------------------------------------------------------------------------
// PT1, PT2, PT8, PX2 through the typed entries
// ---------------------------------------------------------------------------

#[test]
fn pt1_typed_pulses_hold_the_eight_pulses_of_the_oracle() {
    let result = pulses(&pt1("0.8"));
    assert_eq!(result.version, "0.8");
    assert_eq!(result.window.first_frame, "0");
    assert_eq!(result.window.end_frame_exclusive, "288000");
    assert_eq!(result.window.frame_count, "288000");
    assert_rows(&result, PT1);
}

#[test]
fn pt1_typed_pulse_count_is_8() {
    let result = pulse_count(&pt1_count("0.8"));
    assert_eq!(result.version, "0.8");
    assert_eq!(result.count, "8");
    assert_eq!(result.window.frame_count, "288000");
}

#[test]
fn pt1_adjacent_typed_windows_count_2_2_and_4() {
    for (first, end, count) in [
        (0, 72_000, "2"),
        (72_000, 144_000, "2"),
        (144_000, 288_000, "4"),
    ] {
        let request = TypedPulseCountRequest {
            window: window(first, end),
            ..pt1_count("0.8")
        };
        assert_eq!(pulse_count(&request).count, count, "[{first}, {end})");
    }
}

#[test]
fn pt2_typed_changes_stretch_the_step_across_the_join() {
    let request = TypedPulsesRequest {
        changes: vec![change(3, "90", (7, 8), &[2, 2, 3])],
        window: window(0, 330_000),
        ..pt1("0.8")
    };
    assert_rows(&pulses(&request), PT2);
    let count = TypedPulseCountRequest {
        changes: request.changes.clone(),
        window: request.window,
        ..pt1_count("0.8")
    };
    assert_eq!(pulse_count(&count).count, "9");
}

#[test]
fn pt8_typed_fractional_frames_keep_the_exact_time_and_both_frames() {
    let request = TypedPulsesRequest {
        tempo: tempo("140"),
        beat_grouping: vec![2, 2],
        changes: vec![change(3, "90", (7, 8), &[3, 2, 2])],
        window: window(0, 330_000),
        ..pt1("0.8")
    };
    assert_rows(&pulses(&request), PT8);
}

#[test]
fn px2_typed_by_nearest_frame_a_half_frame_before_the_window_belongs_to_it() {
    let request = TypedPulsesRequest {
        cycle_length: cycle(1, 2, DurationUnit::Frames),
        anchor: TypedInstant::Frame {
            frame: 0,
            remainder: None,
        },
        window: window(0, 2),
        assign: Assign::NearestFrame,
        ..pt1("0.8")
    };
    assert_rows(&pulses(&request), PX2);
    let count = TypedPulseCountRequest {
        cycle_length: request.cycle_length,
        anchor: request.anchor,
        window: request.window,
        assign: Assign::NearestFrame,
        ..pt1_count("0.8")
    };
    assert_eq!(pulse_count(&count).count, "4");
}

#[test]
fn frame_rounding_nearest_adds_the_nearest_frame_by_time_too() {
    // PX1: pulses at 0, 1/2, 1 and 3/2 frames have nearest frames 0, 1, 1 and 2.
    let request = TypedPulsesRequest {
        cycle_length: cycle(1, 2, DurationUnit::Frames),
        anchor: TypedInstant::Frame {
            frame: 0,
            remainder: None,
        },
        window: window(0, 2),
        frame_rounding: FrameRounding::Nearest,
        ..pt1("0.8")
    };
    let result = pulses(&request);
    let nearest: Vec<Option<&str>> = result
        .positions
        .iter()
        .map(|position| position.nearest_frame.as_deref())
        .collect();
    assert_eq!(nearest, [Some("0"), Some("1"), Some("1"), Some("2")]);
    let off = TypedPulsesRequest {
        frame_rounding: FrameRounding::Off,
        ..request
    };
    assert!(
        pulses(&off)
            .positions
            .iter()
            .all(|position| position.nearest_frame.is_none())
    );
}

// ---------------------------------------------------------------------------
// The typed and decoded paths agree
// ---------------------------------------------------------------------------

#[test]
fn typed_and_wire_answers_are_equal_for_pt1_in_both_operations() {
    let typed = encode_answer(&Answer::Pulses(pulses(&pt1("0.8"))));
    let wire = answer_any_encoded(pt1_wire("pulses", "0.8", "", ANCHOR_BAR1).as_bytes())
        .expect("PT1 is answered");
    assert_eq!(typed, encode_answer(&wire));

    let typed = encode_answer(&Answer::PulseCount(pulse_count(&pt1_count("0.8"))));
    let wire = answer_any_encoded(pt1_wire("pulse-count", "0.8", "", ANCHOR_BAR1).as_bytes())
        .expect("the count of PT1 is answered");
    assert_eq!(typed, encode_answer(&wire));
}

#[test]
fn a_typed_anchor_of_bar_1_equals_a_wire_request_that_leaves_the_anchor_out() {
    // The typed request has no default and names its anchor; the wire default of
    // an omitted anchor is bar 1, span 1, fraction 0.
    let wire = answer_any_encoded(pt1_wire("pulses", "0.8", "", "").as_bytes())
        .expect("PT1 without an anchor is answered");
    assert_eq!(
        encode_answer(&Answer::Pulses(pulses(&pt1("0.8")))),
        encode_answer(&wire)
    );
}

#[test]
fn typed_with_empty_changes_equals_the_wire_request_without_changes() {
    let wire = answer_any_encoded(pt1_wire("pulses", "0.8", "", ANCHOR_BAR1).as_bytes())
        .expect("answered");
    let wire_empty =
        answer_any_encoded(pt1_wire("pulses", "0.8", r#","changes":[]"#, ANCHOR_BAR1).as_bytes())
            .expect("answered");
    let typed = encode_answer(&Answer::Pulses(pulses(&pt1("0.8"))));
    assert_eq!(typed, encode_answer(&wire));
    assert_eq!(typed, encode_answer(&wire_empty));
}

#[test]
fn the_decoded_entries_answer_what_the_typed_entries_answer() {
    let Ok(AnyRequest::Pulses(decoded)) =
        decode_any_request(pt1_wire("pulses", "0.8", "", ANCHOR_BAR1).as_bytes())
    else {
        panic!("a pulses request");
    };
    let by_decoded = answer_pulses(&decoded).expect("answered");
    assert_eq!(
        encode_answer(&Answer::Pulses(by_decoded)),
        encode_answer(&Answer::Pulses(pulses(&pt1("0.8"))))
    );
    let Ok(AnyRequest::PulseCount(decoded)) =
        decode_any_request(pt1_wire("pulse-count", "0.8", "", ANCHOR_BAR1).as_bytes())
    else {
        panic!("a pulse-count request");
    };
    let by_decoded = answer_pulse_count(&decoded).expect("answered");
    assert_eq!(by_decoded.count, "8");
}

// ---------------------------------------------------------------------------
// PG5: the version gate on the typed path
// ---------------------------------------------------------------------------

#[test]
fn pg5_typed_pulses_naming_0_2_to_0_7_are_refused_like_the_decoded_request() {
    for version in ["0.2", "0.3", "0.4", "0.5", "0.6", "0.7"] {
        let typed = answer_pulses_typed(&pt1(version)).expect_err(version);
        let decoded = decode_any_request(pt1_wire("pulses", version, "", ANCHOR_BAR1).as_bytes())
            .expect_err(version);
        assert_eq!(typed, decoded, "{version}");
        assert_eq!(
            brief(&typed),
            "invalid-field operation allowed-value",
            "{version}"
        );
        assert_eq!(typed.version, version);
    }
}

#[test]
fn pg5_typed_pulse_count_naming_0_2_to_0_7_is_refused_like_the_decoded_request() {
    for version in ["0.2", "0.3", "0.4", "0.5", "0.6", "0.7"] {
        let typed = answer_pulse_count_typed(&pt1_count(version)).expect_err(version);
        let decoded =
            decode_any_request(pt1_wire("pulse-count", version, "", ANCHOR_BAR1).as_bytes())
                .expect_err(version);
        assert_eq!(typed, decoded, "{version}");
    }
}

#[test]
fn pg5_the_typed_refusal_is_the_one_a_name_that_is_not_an_operation_gets() {
    // At 0.7 the decoded request that names `frobnicate` gets the same error.
    let other = decode_any_request(pt1_wire("frobnicate", "0.7", "", ANCHOR_BAR1).as_bytes())
        .expect_err("not an operation");
    assert_eq!(answer_pulses_typed(&pt1("0.7")).expect_err("0.7"), other);
    assert_eq!(
        answer_pulse_count_typed(&pt1_count("0.7")).expect_err("0.7"),
        other
    );
}

#[test]
fn pg5_typed_changes_below_0_8_are_refused_as_the_decoded_request_with_changes_is() {
    // The design says a non-empty `changes` below 0.7 is `unknown-field` at
    // `changes`; for a pulse request the operation is judged first, so the
    // decoded request names `operation`. The typed request must give the same
    // error as the decoded one, whichever it is.
    for version in ["0.2", "0.5", "0.6", "0.7"] {
        let typed = TypedPulsesRequest {
            changes: vec![change(3, "90", (7, 8), &[2, 2, 3])],
            ..pt1(version)
        };
        let decoded =
            decode_any_request(pt1_wire("pulses", version, CHANGES_ONE, ANCHOR_BAR1).as_bytes())
                .expect_err(version);
        let error = answer_pulses_typed(&typed).expect_err(version);
        assert_eq!(error, decoded, "{version}");
        assert_eq!(error.code, ErrorCode::InvalidField, "{version}");
    }
}

#[test]
fn a_malformed_typed_version_is_invalid_field_version_format() {
    for version in ["99", "0", "0.8.1", "v0.8"] {
        let error = answer_pulses_typed(&pt1(version)).expect_err(version);
        assert_eq!(
            brief(&error),
            "invalid-field version version-format",
            "{version:?}"
        );
        let error = answer_pulse_count_typed(&pt1_count(version)).expect_err(version);
        assert_eq!(
            brief(&error),
            "invalid-field version version-format",
            "{version:?}"
        );
    }
}

#[test]
fn a_well_formed_typed_version_above_0_8_is_unsupported_and_lists_eight_versions() {
    let error = answer_pulses_typed(&pt1("0.9")).expect_err("0.9");
    assert_eq!(error.code, ErrorCode::UnsupportedVersion);
    assert_eq!(
        error.supported_versions.as_deref(),
        Some(
            ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]
                .map(str::to_owned)
                .as_slice()
        )
    );
}

// ---------------------------------------------------------------------------
// The typed request runs from step 6: values, in the order of the design
// ---------------------------------------------------------------------------

#[test]
fn typed_value_faults_are_refused_in_the_order_of_the_design() {
    let bad_bar = coordinate(1_010_001, 1, 0, 1);
    let below_floor = coordinate(-1_000, 1, 0, 1);
    let zero_cycle = cycle(0, 1, DurationUnit::Bars);
    let rows = [
        (
            "PV12 the window before the cycle length",
            TypedPulsesRequest {
                window: window(100, 50),
                cycle_length: zero_cycle,
                ..pt1("0.8")
            },
            "invalid-field window.endFrameExclusive allowed-range",
        ),
        (
            "PV13 the cycle length before the anchor",
            TypedPulsesRequest {
                cycle_length: zero_cycle,
                anchor: bad_bar,
                window: window(0, 144_000),
                ..pt1("0.8")
            },
            "invalid-field cycleLength.amount greater-than-zero",
        ),
        (
            "PV14 the window before the anchor, above",
            TypedPulsesRequest {
                window: window(100, 50),
                anchor: bad_bar,
                ..pt1("0.8")
            },
            "invalid-field window.endFrameExclusive allowed-range",
        ),
        (
            "PV14 the window before the anchor, below",
            TypedPulsesRequest {
                window: window(100, 50),
                anchor: below_floor,
                ..pt1("0.8")
            },
            "invalid-field window.endFrameExclusive allowed-range",
        ),
        (
            "a coordinate anchor above bar 1,010,000",
            TypedPulsesRequest {
                anchor: bad_bar,
                window: window(0, 144_000),
                ..pt1("0.8")
            },
            "limit-exceeded anchor.coordinate.bar bar-number",
        ),
        (
            "a coordinate anchor below bar -999",
            TypedPulsesRequest {
                anchor: below_floor,
                window: window(0, 144_000),
                ..pt1("0.8")
            },
            "limit-exceeded anchor.coordinate.bar pre-roll-bars",
        ),
        (
            "PV19 the anchor before the window start",
            TypedPulsesRequest {
                anchor: bad_bar,
                window: window(-96_000_001, 144_000),
                ..pt1("0.8")
            },
            "limit-exceeded anchor.coordinate.bar bar-number",
        ),
        (
            "PV21 the window start before the window end",
            TypedPulsesRequest {
                window: window(-96_000_001, 96_960_000_001),
                ..pt1("0.8")
            },
            "limit-exceeded window.firstFrame pre-roll-bars",
        ),
        (
            "PV22 the window end before the limit of 10,000",
            TypedPulsesRequest {
                cycle_length: cycle(1, 1, DurationUnit::Frames),
                window: window(0, 96_960_000_001),
                ..pt1("0.8")
            },
            "limit-exceeded window.endFrameExclusive bar-number",
        ),
    ];
    for (label, request, expected) in rows {
        let error = answer_pulses_typed(&request).expect_err(label);
        assert_eq!(brief(&error), expected, "{label}");
        let count = TypedPulseCountRequest {
            version: request.version.clone(),
            tempo: request.tempo.clone(),
            meter: request.meter,
            beat_grouping: request.beat_grouping.clone(),
            sample_rate: request.sample_rate,
            changes: request.changes.clone(),
            cycle_length: request.cycle_length,
            anchor: request.anchor,
            window: request.window,
            assign: request.assign,
        };
        let error = answer_pulse_count_typed(&count).expect_err(label);
        assert_eq!(brief(&error), expected, "{label} (pulse-count)");
    }
}

#[test]
fn pc2_typed_a_window_of_10001_is_the_pulses_limit_for_pulses_and_a_count_for_pulse_count() {
    let request = TypedPulsesRequest {
        cycle_length: cycle(1, 1, DurationUnit::Frames),
        window: window(0, 10_001),
        ..pt1("0.8")
    };
    let error = answer_pulses_typed(&request).expect_err("10,001 pulses");
    assert_eq!(brief(&error), "limit-exceeded - pulses");
    assert_eq!(
        error.limit.as_ref().map(|limit| limit.value.as_str()),
        Some("10000")
    );
    let count = TypedPulseCountRequest {
        cycle_length: request.cycle_length,
        window: request.window,
        ..pt1_count("0.8")
    };
    assert_eq!(pulse_count(&count).count, "10001");
}

#[test]
fn pc3_typed_a_count_above_the_exact_bound_is_unrepresentable_for_both_operations() {
    // 10^9 frames of 1/10^30 frame is 10^39 pulses, above 2^127 - 1.
    let ten_to_30 = 1_000_000_000_000_000_000_000_000_000_000_u128;
    let request = TypedPulsesRequest {
        cycle_length: cycle(1, ten_to_30, DurationUnit::Frames),
        window: window(0, 1_000_000_000),
        ..pt1("0.8")
    };
    let error = answer_pulses_typed(&request).expect_err("an unwritable count");
    assert_eq!(
        brief(&error),
        "unrepresentable-value window exact-value-bound"
    );
    let count = TypedPulseCountRequest {
        cycle_length: request.cycle_length,
        window: request.window,
        ..pt1_count("0.8")
    };
    let error = answer_pulse_count_typed(&count).expect_err("an unwritable count");
    assert_eq!(
        brief(&error),
        "unrepresentable-value window exact-value-bound"
    );
}
