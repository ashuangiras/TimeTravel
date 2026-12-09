//! Contract 0.7: the typed Rust entries and `changes`.
//!
//! Each of the ten operations is asked twice about the worked example of the
//! approved proposal (140 quarter-note BPM, 4/4, grouped 2+2, 48 kHz, changing at
//! bar 3 to 90 BPM, 7/8, grouped 3+2+2): once as JSON through the decoded entry
//! (`answer_any_encoded`, the one the command line tool and the bridge call) and
//! once as the typed request of the operation. The two must write the same
//! outcome document, answers and refusals alike.

use timetravel_contract::{
    Answer, Assign, DurationUnit, ErrorCode, decode_any_request, encode_answer_outcome,
};
use timetravel_engine::api::{
    TypedChange, TypedCoincidenceRequest, TypedCoordinate, TypedCountRequest, TypedCycleLength,
    TypedDuration, TypedFraction, TypedGridRequest, TypedInstant, TypedLocateRequest, TypedMeter,
    TypedOffsetItem, TypedOffsetRequest, TypedPhaseRequest, TypedPoint, TypedReexpressRequest,
    TypedResolveRequest, TypedSignedFraction, TypedTempo, TypedTime, TypedUnphaseItem,
    TypedUnphaseRequest, TypedWindow, TypedWindowRequest, answer_any, answer_coincidence_typed,
    answer_count_typed, answer_locate_typed, answer_offset_typed, answer_phase_typed,
    answer_reexpress_typed, answer_resolve_typed, answer_typed, answer_unphase_typed,
    answer_window_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

// ---------------------------------------------------------------------------
// The two forms of each request
// ---------------------------------------------------------------------------

const TIMELINE: &str = r#""tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000"#;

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

fn change(
    bar: i64,
    value: &str,
    (numerator, denominator): (u64, u64),
    grouping: &[u64],
) -> TypedChange {
    TypedChange {
        bar,
        tempo: tempo(value),
        meter: meter(numerator, denominator),
        beat_grouping: grouping.to_vec(),
    }
}

fn change_json(
    bar: i64,
    value: &str,
    (numerator, denominator): (u64, u64),
    grouping: &[u64],
) -> String {
    let groups: Vec<String> = grouping.iter().map(u64::to_string).collect();
    format!(
        r#"{{"at":{{"bar":{bar}}},"tempo":{{"value":"{value}","note":"quarter"}},"meter":{{"numerator":{numerator},"denominator":{denominator}}},"beatGrouping":[{}]}}"#,
        groups.join(",")
    )
}

/// The worked example's one change, in both forms.
fn worked_change() -> (TypedChange, String) {
    (
        change(3, "90", (7, 8), &[3, 2, 2]),
        change_json(3, "90", (7, 8), &[3, 2, 2]),
    )
}

fn changes_member(entries: &[String]) -> String {
    format!(r#""changes":[{}]"#, entries.join(","))
}

fn request_json(version: &str, operation: &str, entries: &[String], members: &str) -> String {
    let mut parts = vec![format!(r#""version":"{version}""#)];
    if !operation.is_empty() {
        parts.push(format!(r#""operation":"{operation}""#));
    }
    parts.push(TIMELINE.to_owned());
    if !entries.is_empty() {
        parts.push(changes_member(entries));
    }
    parts.push(members.to_owned());
    format!("{{{}}}", parts.join(","))
}

fn fraction(numerator: u128, denominator: u128) -> TypedFraction {
    TypedFraction {
        numerator,
        denominator,
    }
}

fn coordinate(bar: i64, span: u64, numerator: u128, denominator: u128) -> TypedCoordinate {
    TypedCoordinate {
        bar,
        span,
        fraction: fraction(numerator, denominator),
    }
}

fn coordinate_json(bar: i64, span: u64, numerator: u128, denominator: u128) -> String {
    format!(
        r#"{{"bar":{bar},"span":{span},"fraction":{{"numerator":"{numerator}","denominator":"{denominator}"}}}}"#
    )
}

fn instant_json(bar: i64, span: u64, numerator: u128, denominator: u128) -> String {
    format!(
        r#"{{"coordinate":{}}}"#,
        coordinate_json(bar, span, numerator, denominator)
    )
}

fn bars(amount: u128) -> TypedCycleLength {
    TypedCycleLength {
        amount: fraction(amount, 1),
        unit: DurationUnit::Bars,
    }
}

fn amount(numerator: i128, unit: DurationUnit) -> TypedDuration {
    TypedDuration {
        amount: TypedSignedFraction {
            numerator,
            denominator: 1,
        },
        unit,
    }
}

fn offset_json(from: &str, amount: i64, unit: &str) -> String {
    format!(
        r#"{{"from":{from},"by":{{"amount":{{"numerator":"{amount}","denominator":"1"}},"unit":"{unit}"}}}}"#
    )
}

/// How one operation is asked, in each form: the JSON request naming `version`
/// with the given change entries, and the typed request with the given changes,
/// both encoded as the outcome document.
struct Operation {
    name: &'static str,
    decoded: fn(&str, &[String]) -> String,
    typed: fn(&str, Vec<TypedChange>) -> String,
}

fn decoded_outcome(text: &str) -> String {
    let request = decode_any_request(text.as_bytes());
    match request {
        Ok(request) => encode_answer_outcome(&answer_any(&request)),
        Err(error) => encode_answer_outcome(&Err(error)),
    }
}

fn grid_json(version: &str, entries: &[String]) -> String {
    request_json(
        version,
        "",
        entries,
        r#""startBar":1,"barCount":3,"divisions":[2,5]"#,
    )
}

fn grid_typed(version: &str, changes: Vec<TypedChange>) -> String {
    encode_answer_outcome(
        &answer_typed(&TypedGridRequest {
            version: version.to_owned(),
            tempo: tempo("140"),
            meter: meter(4, 4),
            beat_grouping: vec![2, 2],
            sample_rate: 48_000,
            changes,
            start_bar: 1,
            bar_count: 3,
            divisions: vec![2, 5],
            frame_rounding: FrameRounding::Off,
        })
        .map(Answer::Grid),
    )
}

fn resolve_json(version: &str, entries: &[String]) -> String {
    let members = format!(
        r#""points":[{},{}],"divisions":[45000]"#,
        coordinate_json(2, 2, 1, 2),
        coordinate_json(3, 1, 0, 1)
    );
    request_json(version, "resolve", entries, &members)
}

fn resolve_typed(version: &str, changes: Vec<TypedChange>) -> String {
    encode_answer_outcome(
        &answer_resolve_typed(&TypedResolveRequest {
            version: version.to_owned(),
            tempo: tempo("140"),
            meter: meter(4, 4),
            beat_grouping: vec![2, 2],
            sample_rate: 48_000,
            changes,
            points: vec![coordinate(2, 2, 1, 2), coordinate(3, 1, 0, 1)],
            divisions: vec![45_000],
            frame_rounding: FrameRounding::Off,
        })
        .map(Answer::Resolve),
    )
}

fn reexpress_json(version: &str, entries: &[String]) -> String {
    let members = format!(
        r#""points":[{{"coordinate":{}}},{{"frame":"164571","remainder":{{"numerator":"3","denominator":"7"}}}}],"sampleRates":[44100,96000]"#,
        coordinate_json(2, 2, 1, 2)
    );
    request_json(version, "reexpress", entries, &members)
}

fn reexpress_typed(version: &str, changes: Vec<TypedChange>) -> String {
    encode_answer_outcome(
        &answer_reexpress_typed(&TypedReexpressRequest {
            version: version.to_owned(),
            tempo: tempo("140"),
            meter: meter(4, 4),
            beat_grouping: vec![2, 2],
            sample_rate: 48_000,
            changes,
            points: vec![
                TypedPoint::Coordinate(coordinate(2, 2, 1, 2)),
                TypedPoint::Frame {
                    frame: 164_571,
                    remainder: Some(fraction(3, 7)),
                },
            ],
            sample_rates: vec![44_100, 96_000],
            frame_rounding: FrameRounding::Off,
        })
        .map(Answer::Reexpress),
    )
}

fn locate_json(version: &str, entries: &[String]) -> String {
    request_json(
        version,
        "locate",
        entries,
        r#""times":[{"frame":"164571"},{"seconds":{"numerator":"5","denominator":"2"}}],"divisions":[3]"#,
    )
}

fn locate_typed(version: &str, changes: Vec<TypedChange>) -> String {
    encode_answer_outcome(
        &answer_locate_typed(&TypedLocateRequest {
            version: version.to_owned(),
            tempo: tempo("140"),
            meter: meter(4, 4),
            beat_grouping: vec![2, 2],
            sample_rate: 48_000,
            changes,
            times: vec![
                TypedTime::Frame {
                    frame: 164_571,
                    remainder: None,
                },
                TypedTime::Seconds(TypedSignedFraction {
                    numerator: 5,
                    denominator: 2,
                }),
            ],
            divisions: vec![3],
            frame_rounding: FrameRounding::Off,
        })
        .map(Answer::Locate),
    )
}

fn offset_request_json(version: &str, entries: &[String]) -> String {
    let members = format!(
        r#""items":[{},{}],"divisions":[45000]"#,
        offset_json(&coordinate_json(2, 2, 1, 2), 1, "bars"),
        offset_json(&coordinate_json(2, 2, 1, 2), 48_000, "frames"),
    );
    request_json(version, "offset", entries, &members)
}

fn offset_typed(version: &str, changes: Vec<TypedChange>) -> String {
    encode_answer_outcome(
        &answer_offset_typed(&TypedOffsetRequest {
            version: version.to_owned(),
            tempo: tempo("140"),
            meter: meter(4, 4),
            beat_grouping: vec![2, 2],
            sample_rate: 48_000,
            changes,
            items: vec![
                TypedOffsetItem {
                    from: coordinate(2, 2, 1, 2),
                    by: amount(1, DurationUnit::Bars),
                },
                TypedOffsetItem {
                    from: coordinate(2, 2, 1, 2),
                    by: amount(48_000, DurationUnit::Frames),
                },
            ],
            divisions: vec![45_000],
            frame_rounding: FrameRounding::Off,
        })
        .map(Answer::Offset),
    )
}

fn phase_json(version: &str, entries: &[String]) -> String {
    let members = format!(
        r#""cycleLength":{{"amount":{{"numerator":"2","denominator":"1"}},"unit":"bars"}},"points":[{},{}]"#,
        instant_json(4, 1, 0, 1),
        instant_json(2, 2, 1, 2)
    );
    request_json(version, "phase", entries, &members)
}

fn phase_typed(version: &str, changes: Vec<TypedChange>) -> String {
    encode_answer_outcome(
        &answer_phase_typed(&TypedPhaseRequest {
            version: version.to_owned(),
            tempo: tempo("140"),
            meter: meter(4, 4),
            beat_grouping: vec![2, 2],
            sample_rate: 48_000,
            changes,
            cycle_length: bars(2),
            anchor: TypedInstant::Coordinate(coordinate(1, 1, 0, 1)),
            points: vec![
                TypedInstant::Coordinate(coordinate(4, 1, 0, 1)),
                TypedInstant::Coordinate(coordinate(2, 2, 1, 2)),
            ],
        })
        .map(Answer::Phase),
    )
}

fn unphase_json(version: &str, entries: &[String]) -> String {
    request_json(
        version,
        "unphase",
        entries,
        r#""cycleLength":{"amount":{"numerator":"2","denominator":"1"},"unit":"bars"},"items":[{"cycle":"1","phase":{"numerator":"1","denominator":"2"}}],"divisions":[45000]"#,
    )
}

fn unphase_typed(version: &str, changes: Vec<TypedChange>) -> String {
    encode_answer_outcome(
        &answer_unphase_typed(&TypedUnphaseRequest {
            version: version.to_owned(),
            tempo: tempo("140"),
            meter: meter(4, 4),
            beat_grouping: vec![2, 2],
            sample_rate: 48_000,
            changes,
            cycle_length: bars(2),
            anchor: TypedInstant::Coordinate(coordinate(1, 1, 0, 1)),
            items: vec![TypedUnphaseItem {
                cycle: 1,
                phase: fraction(1, 2),
            }],
            divisions: vec![45_000],
            frame_rounding: FrameRounding::Off,
        })
        .map(Answer::Unphase),
    )
}

fn coincidence_json(version: &str, entries: &[String]) -> String {
    request_json(
        version,
        "coincidence",
        entries,
        r#""cycleLengths":[{"amount":{"numerator":"3","denominator":"1"},"unit":"bars"},{"amount":{"numerator":"4","denominator":"1"},"unit":"bars"}],"count":2,"divisions":[45000]"#,
    )
}

fn coincidence_typed(version: &str, changes: Vec<TypedChange>) -> String {
    encode_answer_outcome(
        &answer_coincidence_typed(&TypedCoincidenceRequest {
            version: version.to_owned(),
            tempo: tempo("140"),
            meter: meter(4, 4),
            beat_grouping: vec![2, 2],
            sample_rate: 48_000,
            changes,
            cycle_lengths: vec![bars(3), bars(4)],
            anchor: TypedInstant::Coordinate(coordinate(1, 1, 0, 1)),
            count: 2,
            divisions: vec![45_000],
            frame_rounding: FrameRounding::Off,
        })
        .map(Answer::Coincidence),
    )
}

fn window_json(version: &str, entries: &[String]) -> String {
    request_json(
        version,
        "window",
        entries,
        r#""window":{"firstFrame":"0","endFrameExclusive":"200000"},"divisions":[2,45000],"assign":"time""#,
    )
}

fn window_typed(version: &str, changes: Vec<TypedChange>) -> String {
    encode_answer_outcome(
        &answer_window_typed(&TypedWindowRequest {
            version: version.to_owned(),
            tempo: tempo("140"),
            meter: meter(4, 4),
            beat_grouping: vec![2, 2],
            sample_rate: 48_000,
            changes,
            window: TypedWindow {
                first_frame: 0,
                end_frame_exclusive: 200_000,
            },
            divisions: vec![2, 45_000],
            assign: Assign::Time,
            frame_rounding: FrameRounding::Off,
        })
        .map(Answer::Window),
    )
}

fn count_json(version: &str, entries: &[String]) -> String {
    request_json(
        version,
        "count",
        entries,
        r#""window":{"firstFrame":"0","endFrameExclusive":"388572"},"divisions":[45000],"assign":"time""#,
    )
}

fn count_typed(version: &str, changes: Vec<TypedChange>) -> String {
    encode_answer_outcome(
        &answer_count_typed(&TypedCountRequest {
            version: version.to_owned(),
            tempo: tempo("140"),
            meter: meter(4, 4),
            beat_grouping: vec![2, 2],
            sample_rate: 48_000,
            changes,
            window: TypedWindow {
                first_frame: 0,
                end_frame_exclusive: 388_572,
            },
            divisions: vec![45_000],
            assign: Assign::Time,
        })
        .map(Answer::Count),
    )
}

fn operations() -> Vec<Operation> {
    vec![
        Operation {
            name: "grid",
            decoded: grid_json,
            typed: grid_typed,
        },
        Operation {
            name: "resolve",
            decoded: resolve_json,
            typed: resolve_typed,
        },
        Operation {
            name: "reexpress",
            decoded: reexpress_json,
            typed: reexpress_typed,
        },
        Operation {
            name: "locate",
            decoded: locate_json,
            typed: locate_typed,
        },
        Operation {
            name: "offset",
            decoded: offset_request_json,
            typed: offset_typed,
        },
        Operation {
            name: "phase",
            decoded: phase_json,
            typed: phase_typed,
        },
        Operation {
            name: "unphase",
            decoded: unphase_json,
            typed: unphase_typed,
        },
        Operation {
            name: "coincidence",
            decoded: coincidence_json,
            typed: coincidence_typed,
        },
        Operation {
            name: "window",
            decoded: window_json,
            typed: window_typed,
        },
        Operation {
            name: "count",
            decoded: count_json,
            typed: count_typed,
        },
    ]
}

// ---------------------------------------------------------------------------
// The tests
// ---------------------------------------------------------------------------

#[test]
fn the_ten_operations_answer_the_worked_example_alike_in_both_forms() {
    let (typed_change, json_change) = worked_change();
    for operation in operations() {
        let decoded = decoded_outcome(&(operation.decoded)(
            "0.7",
            std::slice::from_ref(&json_change),
        ));
        let typed = (operation.typed)("0.7", vec![typed_change.clone()]);
        assert!(
            !decoded.contains(r#""kind":"error""#),
            "{}: the decoded request is answered: {decoded}",
            operation.name
        );
        assert_eq!(typed, decoded, "{}", operation.name);
    }
}

#[test]
fn the_change_is_in_effect_in_both_forms() {
    // Bar 3 starts at the exact join, frame 164,571 and 3/7 of a frame.
    let (typed_change, _) = worked_change();
    let typed = resolve_typed("0.7", vec![typed_change]);
    assert!(
        typed.contains(
            r#""time":{"frame":"164571","remainder":{"numerator":"3","denominator":"7"}}"#
        ),
        "{typed}"
    );
    let without = resolve_typed("0.7", Vec::new());
    assert_ne!(typed, without);
}

#[test]
fn an_empty_list_is_the_same_request_at_0_6_and_0_7() {
    for operation in operations() {
        for version in ["0.6", "0.7"] {
            let typed = (operation.typed)(version, Vec::new());
            let decoded = decoded_outcome(&(operation.decoded)(version, &[]));
            assert!(
                !typed.contains(r#""kind":"error""#),
                "{} at {version}: {typed}",
                operation.name
            );
            assert_eq!(typed, decoded, "{} at {version}", operation.name);
        }
    }
}

#[test]
fn a_typed_request_before_0_7_with_changes_is_the_decoded_unknown_field() {
    let (typed_change, json_change) = worked_change();
    for operation in operations() {
        let typed = (operation.typed)("0.6", vec![typed_change.clone()]);
        let decoded = decoded_outcome(&(operation.decoded)(
            "0.6",
            std::slice::from_ref(&json_change),
        ));
        assert!(
            decoded.contains(r#""code":"invalid-field""#)
                && decoded.contains(r#""rule":"unknown-field""#)
                && decoded.contains(r#""field":"changes""#),
            "{}: {decoded}",
            operation.name
        );
        assert_eq!(typed, decoded, "{}", operation.name);
    }
}

#[test]
fn the_gate_is_judged_before_the_value_checks() {
    // A bad tempo at bar 3 of a 0.6 request is still `unknown-field` at `changes`.
    let typed = grid_typed("0.6", vec![change(1, "abc", (7, 8), &[3, 3])]);
    assert!(
        typed.contains(r#""rule":"unknown-field""#) && typed.contains(r#""field":"changes""#),
        "{typed}"
    );
}

fn refusal(name: &str, typed: &[TypedChange], json: &[String], rule: &str, field: &str) {
    for operation in operations() {
        let typed_text = (operation.typed)("0.7", typed.to_vec());
        let decoded_text = decoded_outcome(&(operation.decoded)("0.7", json));
        assert!(
            decoded_text.contains(&format!(r#""rule":"{rule}""#))
                && decoded_text.contains(&format!(r#""field":"{field}""#)),
            "{name} / {}: {decoded_text}",
            operation.name
        );
        assert_eq!(typed_text, decoded_text, "{name} / {}", operation.name);
    }
}

#[test]
fn typed_refusals_equal_the_decoded_ones() {
    let good = change(3, "90", (7, 8), &[3, 2, 2]);
    let good_json = change_json(3, "90", (7, 8), &[3, 2, 2]);

    refusal(
        "bar 1",
        &[change(1, "90", (7, 8), &[3, 2, 2])],
        &[change_json(1, "90", (7, 8), &[3, 2, 2])],
        "allowed-range",
        "changes[0].at.bar",
    );
    refusal(
        "a negative bar",
        &[change(-5, "90", (7, 8), &[3, 2, 2])],
        &[change_json(-5, "90", (7, 8), &[3, 2, 2])],
        "allowed-range",
        "changes[0].at.bar",
    );
    refusal(
        "order",
        &[good.clone(), change(3, "100", (4, 4), &[2, 2])],
        &[good_json.clone(), change_json(3, "100", (4, 4), &[2, 2])],
        "change-order",
        "changes[1].at.bar",
    );
    refusal(
        "descending order",
        &[good.clone(), change(2, "100", (4, 4), &[2, 2])],
        &[good_json.clone(), change_json(2, "100", (4, 4), &[2, 2])],
        "change-order",
        "changes[1].at.bar",
    );
    refusal(
        "a bad tempo",
        &[change(3, "abc", (7, 8), &[3, 2, 2])],
        &[change_json(3, "abc", (7, 8), &[3, 2, 2])],
        "tempo-text",
        "changes[0].tempo.value",
    );
    refusal(
        "a grouping that does not add up",
        &[good.clone(), change(4, "90", (7, 8), &[3, 2])],
        &[good_json, change_json(4, "90", (7, 8), &[3, 2])],
        "grouping-sum",
        "changes[1].beatGrouping",
    );
}

#[test]
fn typed_limits_equal_the_decoded_ones() {
    let many: Vec<TypedChange> = (2..=258)
        .map(|bar| change(bar, "140", (4, 4), &[2, 2]))
        .collect();
    let many_json: Vec<String> = (2..=258)
        .map(|bar| change_json(bar, "140", (4, 4), &[2, 2]))
        .collect();
    for operation in operations() {
        let typed = (operation.typed)("0.7", many.clone());
        let decoded = decoded_outcome(&(operation.decoded)("0.7", &many_json));
        assert!(
            decoded.contains(r#""code":"limit-exceeded""#)
                && decoded.contains(r#""name":"changes-per-request""#)
                && decoded.contains(r#""field":"changes""#),
            "{}: {decoded}",
            operation.name
        );
        assert_eq!(typed, decoded, "{}", operation.name);
    }
    let last = change(1_010_001, "90", (7, 8), &[3, 2, 2]);
    let last_json = change_json(1_010_001, "90", (7, 8), &[3, 2, 2]);
    let typed = grid_typed("0.7", vec![last]);
    let decoded = decoded_outcome(&grid_json("0.7", &[last_json]));
    assert!(
        decoded.contains(r#""name":"bar-number""#)
            && decoded.contains(r#""field":"changes[0].at.bar""#),
        "{decoded}"
    );
    assert_eq!(typed, decoded);
}

#[test]
fn the_error_code_of_the_gate_is_invalid_field() {
    let (typed_change, _) = worked_change();
    let Err(error) = answer_typed(&TypedGridRequest {
        version: "0.5".to_owned(),
        tempo: tempo("140"),
        meter: meter(4, 4),
        beat_grouping: vec![2, 2],
        sample_rate: 48_000,
        changes: vec![typed_change],
        start_bar: 1,
        bar_count: 1,
        divisions: vec![],
        frame_rounding: FrameRounding::Off,
    }) else {
        panic!("a 0.5 request with changes is refused");
    };
    assert_eq!(error.code, ErrorCode::InvalidField);
    assert_eq!(error.rule.as_deref(), Some("unknown-field"));
    assert_eq!(error.field.as_deref(), Some("changes"));
}
