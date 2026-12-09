//! The typed entries and the decoded entry give the same answer for the same request, at 0.5
//! (where nothing before bar 1 is read) and at 0.6 (where it is), for every operation: the version
//! gate of the position domain is one function, `ContractVersion::position_domain()`, read by the
//! decoder and by the value checks of both entries.
//!
//! Each case names a position before bar 1 (a bar below 1, a negative frame or amount of seconds, or an
//! offset or cycle that reaches before it). The JSON text goes through `answer_any_encoded`; the same
//! request, built by hand, goes through the typed entry of its operation.

use timetravel_contract::{Answer, Assign, ContractError, DurationUnit};
use timetravel_engine::api::{
    TypedCoincidenceRequest, TypedCoordinate, TypedCountRequest, TypedCycleLength, TypedDuration,
    TypedFraction, TypedGridRequest, TypedInstant, TypedLocateRequest, TypedMeter, TypedOffsetItem,
    TypedOffsetRequest, TypedPhaseRequest, TypedPoint, TypedReexpressRequest, TypedResolveRequest,
    TypedSignedFraction, TypedTempo, TypedTime, TypedUnphaseItem, TypedUnphaseRequest, TypedWindow,
    TypedWindowRequest, answer_any_encoded, answer_coincidence_typed, answer_count_typed,
    answer_locate_typed, answer_offset_typed, answer_phase_typed, answer_reexpress_typed,
    answer_resolve_typed, answer_typed, answer_unphase_typed, answer_window_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

const TIMELINE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
const ZERO: &str = r#"{"numerator":"0","denominator":"1"}"#;

fn json(version: &str, operation: Option<&str>, members: &str) -> String {
    let operation = operation.map_or_else(String::new, |name| format!(r#""operation":"{name}","#));
    format!(r#"{{"version":"{version}",{operation}{TIMELINE},{members}}}"#)
}

fn coordinate_json(bar: i64) -> String {
    format!(r#"{{"bar":{bar},"span":1,"fraction":{ZERO}}}"#)
}

fn tempo() -> TypedTempo {
    TypedTempo {
        value: "120".to_owned(),
        note: CountedNote::Quarter,
        dotted: false,
    }
}

const fn meter() -> TypedMeter {
    TypedMeter {
        numerator: 4,
        denominator: 4,
    }
}

fn beats() -> Vec<u64> {
    vec![1, 1, 1, 1]
}

const fn at(bar: i64) -> TypedCoordinate {
    TypedCoordinate {
        bar,
        span: 1,
        fraction: TypedFraction {
            numerator: 0,
            denominator: 1,
        },
    }
}

const fn signed(numerator: i128, denominator: u128) -> TypedSignedFraction {
    TypedSignedFraction {
        numerator,
        denominator,
    }
}

const fn one_bar() -> TypedCycleLength {
    TypedCycleLength {
        amount: TypedFraction {
            numerator: 1,
            denominator: 1,
        },
        unit: DurationUnit::Bars,
    }
}

const ONE_BAR_JSON: &str = r#"{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"}"#;

/// One case: the JSON request and the answer of the typed entry, for a version.
type Case = (String, Result<Answer, ContractError>);

fn cases(version: &str) -> Vec<(&'static str, Case)> {
    let v = || version.to_owned();
    let mut all: Vec<(&'static str, Case)> = Vec::new();
    all.push((
        "grid, start bar 0",
        (
            json(
                version,
                None,
                r#""startBar":0,"barCount":1,"divisions":[2]"#,
            ),
            answer_typed(&TypedGridRequest {
                version: v(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                changes: Vec::new(),
                start_bar: 0,
                bar_count: 1,
                divisions: vec![2],
                frame_rounding: FrameRounding::Off,
            })
            .map(Answer::Grid),
        ),
    ));
    all.push((
        "grid, start bar -1",
        (
            json(
                version,
                None,
                r#""startBar":-1,"barCount":1,"divisions":[]"#,
            ),
            answer_typed(&TypedGridRequest {
                version: v(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                changes: Vec::new(),
                start_bar: -1,
                bar_count: 1,
                divisions: vec![],
                frame_rounding: FrameRounding::Off,
            })
            .map(Answer::Grid),
        ),
    ));
    all.push((
        "resolve, bar 0",
        (
            json(
                version,
                Some("resolve"),
                &format!(r#""points":[{}]"#, coordinate_json(0)),
            ),
            answer_resolve_typed(&TypedResolveRequest {
                version: v(),
                changes: Vec::new(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                points: vec![at(0)],
                divisions: vec![],
                frame_rounding: FrameRounding::Off,
            })
            .map(Answer::Resolve),
        ),
    ));
    all.push((
        "reexpress, frame -1",
        (
            json(
                version,
                Some("reexpress"),
                r#""points":[{"frame":"-1"}],"sampleRates":[44100]"#,
            ),
            answer_reexpress_typed(&TypedReexpressRequest {
                version: v(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                changes: Vec::new(),
                points: vec![TypedPoint::Frame {
                    frame: -1,
                    remainder: None,
                }],
                sample_rates: vec![44100],
                frame_rounding: FrameRounding::Off,
            })
            .map(Answer::Reexpress),
        ),
    ));
    all.push((
        "reexpress, coordinate in bar -1",
        (
            json(
                version,
                Some("reexpress"),
                &format!(
                    r#""points":[{{"coordinate":{}}}],"sampleRates":[44100]"#,
                    coordinate_json(-1)
                ),
            ),
            answer_reexpress_typed(&TypedReexpressRequest {
                version: v(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                changes: Vec::new(),
                points: vec![TypedPoint::Coordinate(at(-1))],
                sample_rates: vec![44100],
                frame_rounding: FrameRounding::Off,
            })
            .map(Answer::Reexpress),
        ),
    ));
    for (label, text, time) in [
        (
            "locate, frame -1",
            r#"{"frame":"-1"}"#,
            TypedTime::Frame {
                frame: -1,
                remainder: None,
            },
        ),
        (
            "locate, seconds -1/2",
            r#"{"seconds":{"numerator":"-1","denominator":"2"}}"#,
            TypedTime::Seconds(signed(-1, 2)),
        ),
    ] {
        all.push((
            label,
            (
                json(version, Some("locate"), &format!(r#""times":[{text}]"#)),
                answer_locate_typed(&TypedLocateRequest {
                    version: v(),
                    changes: Vec::new(),
                    tempo: tempo(),
                    meter: meter(),
                    beat_grouping: beats(),
                    sample_rate: 48000,
                    times: vec![time],
                    divisions: vec![],
                    frame_rounding: FrameRounding::Off,
                })
                .map(Answer::Locate),
            ),
        ));
    }
    for (label, from, amount, unit, unit_name) in [
        (
            "offset, source in bar 0",
            0,
            1,
            DurationUnit::Frames,
            "frames",
        ),
        (
            "offset, target one frame before the origin",
            1,
            -1,
            DurationUnit::Frames,
            "frames",
        ),
        (
            "offset, target a beat before the origin",
            1,
            -1,
            DurationUnit::Spans,
            "spans",
        ),
    ] {
        all.push((
            label,
            (
                json(
                    version,
                    Some("offset"),
                    &format!(
                        r#""items":[{{"from":{},"by":{{"amount":{{"numerator":"{amount}","denominator":"1"}},"unit":"{unit_name}"}}}}]"#,
                        coordinate_json(from)
                    ),
                ),
                answer_offset_typed(&TypedOffsetRequest {
                    version: v(),
                    changes: Vec::new(),
                    tempo: tempo(),
                    meter: meter(),
                    beat_grouping: beats(),
                    sample_rate: 48000,
                    items: vec![TypedOffsetItem {
                        from: at(from),
                        by: TypedDuration {
                            amount: signed(amount, 1),
                            unit,
                        },
                    }],
                    divisions: vec![],
                    frame_rounding: FrameRounding::Off,
                })
                .map(Answer::Offset),
            ),
        ));
    }
    all.push((
        "window, first frame -1",
        (
            json(
                version,
                Some("window"),
                r#""window":{"firstFrame":"-1","endFrameExclusive":"20000"},"divisions":[2]"#,
            ),
            answer_window_typed(&TypedWindowRequest {
                version: v(),
                changes: Vec::new(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                window: TypedWindow {
                    first_frame: -1,
                    end_frame_exclusive: 20000,
                },
                divisions: vec![2],
                assign: Assign::Time,
                frame_rounding: FrameRounding::Off,
            })
            .map(Answer::Window),
        ),
    ));
    all.push((
        "count, first frame -1 and end -2",
        (
            json(
                version,
                Some("count"),
                r#""window":{"firstFrame":"-1","endFrameExclusive":"-2"},"divisions":[2]"#,
            ),
            answer_count_typed(&TypedCountRequest {
                version: v(),
                changes: Vec::new(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                window: TypedWindow {
                    first_frame: -1,
                    end_frame_exclusive: -2,
                },
                divisions: vec![2],
                assign: Assign::Time,
            })
            .map(Answer::Count),
        ),
    ));
    all.push((
        "phase, anchor frame -1",
        (
            json(
                version,
                Some("phase"),
                &format!(
                    r#""cycleLength":{ONE_BAR_JSON},"anchor":{{"frame":"-1"}},"points":[{{"coordinate":{}}}]"#,
                    coordinate_json(1)
                ),
            ),
            answer_phase_typed(&TypedPhaseRequest {
                version: v(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                changes: Vec::new(),
                cycle_length: one_bar(),
                anchor: TypedInstant::Frame {
                    frame: -1,
                    remainder: None,
                },
                points: vec![TypedInstant::Coordinate(at(1))],
            })
            .map(Answer::Phase),
        ),
    ));
    all.push((
        "phase, a point of seconds -1/2",
        (
            json(
                version,
                Some("phase"),
                &format!(
                    r#""cycleLength":{ONE_BAR_JSON},"anchor":{{"coordinate":{}}},"points":[{{"seconds":{{"numerator":"-1","denominator":"2"}}}}]"#,
                    coordinate_json(1)
                ),
            ),
            answer_phase_typed(&TypedPhaseRequest {
                version: v(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                changes: Vec::new(),
                cycle_length: one_bar(),
                anchor: TypedInstant::Coordinate(at(1)),
                points: vec![TypedInstant::Seconds(signed(-1, 2))],
            })
            .map(Answer::Phase),
        ),
    ));
    all.push((
        "unphase, anchor seconds -1/2 and cycle -1",
        (
            json(
                version,
                Some("unphase"),
                &format!(
                    r#""cycleLength":{ONE_BAR_JSON},"anchor":{{"seconds":{{"numerator":"-1","denominator":"2"}}}},"items":[{{"cycle":"-1","phase":{ZERO}}}]"#
                ),
            ),
            answer_unphase_typed(&TypedUnphaseRequest {
                version: v(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                changes: Vec::new(),
                cycle_length: one_bar(),
                anchor: TypedInstant::Seconds(signed(-1, 2)),
                items: vec![TypedUnphaseItem {
                    cycle: -1,
                    phase: TypedFraction {
                        numerator: 0,
                        denominator: 1,
                    },
                }],
                divisions: vec![],
                frame_rounding: FrameRounding::Off,
            })
            .map(Answer::Unphase),
        ),
    ));
    all.push((
        "unphase, a cycle before the origin from nonnegative inputs",
        (
            json(
                version,
                Some("unphase"),
                &format!(
                    r#""cycleLength":{ONE_BAR_JSON},"items":[{{"cycle":"-1","phase":{ZERO}}}]"#
                ),
            ),
            answer_unphase_typed(&TypedUnphaseRequest {
                version: v(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                changes: Vec::new(),
                cycle_length: one_bar(),
                anchor: TypedInstant::Coordinate(at(1)),
                items: vec![TypedUnphaseItem {
                    cycle: -1,
                    phase: TypedFraction {
                        numerator: 0,
                        denominator: 1,
                    },
                }],
                divisions: vec![],
                frame_rounding: FrameRounding::Off,
            })
            .map(Answer::Unphase),
        ),
    ));
    all.push((
        "coincidence, anchor frame -1",
        (
            json(
                version,
                Some("coincidence"),
                &format!(r#""cycleLengths":[{ONE_BAR_JSON}],"anchor":{{"frame":"-1"}},"count":2"#),
            ),
            answer_coincidence_typed(&TypedCoincidenceRequest {
                version: v(),
                changes: Vec::new(),
                tempo: tempo(),
                meter: meter(),
                beat_grouping: beats(),
                sample_rate: 48000,
                cycle_lengths: vec![one_bar()],
                anchor: TypedInstant::Frame {
                    frame: -1,
                    remainder: None,
                },
                count: 2,
                divisions: vec![],
                frame_rounding: FrameRounding::Off,
            })
            .map(Answer::Coincidence),
        ),
    ));
    all
}

#[test]
fn typed_and_decoded_entries_agree_for_every_operation_at_0_5_and_0_6() {
    for version in ["0.5", "0.6"] {
        let all = cases(version);
        assert_eq!(all.len(), 17, "{version}");
        for (label, (text, typed)) in all {
            let decoded = answer_any_encoded(text.as_bytes());
            assert_eq!(decoded, typed, "{version}: {label}");
        }
    }
}

#[test]
fn at_0_5_every_case_is_refused_and_at_0_6_every_case_is_answered_except_the_count_whose_end_precedes_its_start()
 {
    for (label, (_, typed)) in cases("0.5") {
        let error = typed.expect_err(label);
        assert_eq!(error.version, "0.5", "{label}");
    }
    let answered = cases("0.6")
        .into_iter()
        .filter(|(_, (_, typed))| typed.is_ok())
        .count();
    // `count` with an end before the first frame is refused whatever the version.
    assert_eq!(answered, 16);
}
