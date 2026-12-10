//! The typed entries for the 0.3 operations (`answer_locate_typed`,
//! `answer_offset_typed`) and the decoded entries (`answer_locate`,
//! `answer_offset`): the same request through each way in gives the same
//! answer, and the version gate and the extreme values behave as on the wire.
//!
//! Written before the behaviour: until the entries exist this file does not
//! compile, which is the red state. The dispatcher is tested in `timing.rs`.

use timetravel_contract::{
    Answer, AnyRequest, ContractError, ContractVersion, DurationUnit, ErrorCode, LocateResult,
    OffsetResult, decode_any_request,
};
use timetravel_engine::api::{
    TypedCoordinate, TypedDuration, TypedFraction, TypedLocateRequest, TypedMeter, TypedOffsetItem,
    TypedOffsetRequest, TypedSignedFraction, TypedTempo, TypedTime, answer_any_encoded,
    answer_locate, answer_locate_typed, answer_offset, answer_offset_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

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

fn locate_request(
    times: Vec<TypedTime>,
    divisions: Vec<u64>,
    frame_rounding: FrameRounding,
) -> TypedLocateRequest {
    TypedLocateRequest {
        version: "0.3".to_owned(),
        changes: Vec::new(),
        tempo: tempo(),
        meter: meter(),
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        times,
        divisions,
        frame_rounding,
    }
}

fn offset_request(items: Vec<TypedOffsetItem>) -> TypedOffsetRequest {
    TypedOffsetRequest {
        version: "0.3".to_owned(),
        changes: Vec::new(),
        tempo: tempo(),
        meter: meter(),
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        items,
        divisions: vec![3, 4],
        frame_rounding: FrameRounding::Nearest,
    }
}

const fn fraction(numerator: u128, denominator: u128) -> TypedFraction {
    TypedFraction {
        numerator,
        denominator,
    }
}

const fn signed_fraction(numerator: i128, denominator: u128) -> TypedSignedFraction {
    TypedSignedFraction {
        numerator,
        denominator,
    }
}

const fn at(bar: i64, span: u64, numerator: u128, denominator: u128) -> TypedCoordinate {
    TypedCoordinate {
        bar,
        span,
        fraction: fraction(numerator, denominator),
    }
}

const fn by(numerator: i128, denominator: u128, unit: DurationUnit) -> TypedDuration {
    TypedDuration {
        amount: TypedSignedFraction {
            numerator,
            denominator,
        },
        unit,
    }
}

const TA: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;

fn located(answer: Result<Answer, ContractError>) -> LocateResult {
    match answer {
        Ok(Answer::Locate(result)) => result,
        other => panic!("a locate result was expected, got {other:?}"),
    }
}

fn offset_of(answer: Result<Answer, ContractError>) -> OffsetResult {
    match answer {
        Ok(Answer::Offset(result)) => result,
        other => panic!("an offset result was expected, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// The same request, three ways in
// ---------------------------------------------------------------------------

#[test]
fn typed_locate_gives_the_same_result_as_the_encoded_and_the_decoded_request() {
    let text = format!(
        r#"{{"version":"0.3","operation":"locate",{TA},"times":[{{"frame":"4400"}},{{"frame":"3428","remainder":{{"numerator":"4","denominator":"7"}}}},{{"seconds":{{"numerator":"1","denominator":"7"}}}}],"divisions":[5,6,7],"frameRounding":"nearest"}}"#
    );
    let encoded = located(answer_any_encoded(text.as_bytes()));
    let Ok(AnyRequest::Locate(decoded)) = decode_any_request(text.as_bytes()) else {
        panic!("a locate request");
    };
    assert_eq!(answer_locate(&decoded).expect("answered"), encoded);
    let typed = locate_request(
        vec![
            TypedTime::Frame {
                frame: 4_400,
                remainder: None,
            },
            TypedTime::Frame {
                frame: 3_428,
                remainder: Some(fraction(4, 7)),
            },
            TypedTime::Seconds(signed_fraction(1, 7)),
        ],
        vec![5, 6, 7],
        FrameRounding::Nearest,
    );
    assert_eq!(answer_locate_typed(&typed).expect("answered"), encoded);
    // The tie at 4,400 is the later tick, with a negative residual.
    let residual = encoded.located[0].residual.as_ref().expect("a residual");
    assert_eq!(
        (residual.numerator.as_str(), residual.denominator.as_str()),
        ("-400", "1")
    );
}

#[test]
fn typed_offset_gives_the_same_result_as_the_encoded_and_the_decoded_request() {
    let text = format!(
        r#"{{"version":"0.3","operation":"offset",{TA},"items":[{{"from":{{"bar":1,"span":1,"fraction":{{"numerator":"0","denominator":"1"}}}},"by":{{"amount":{{"numerator":"1","denominator":"3"}},"unit":"spans"}}}},{{"from":{{"bar":2,"span":1,"fraction":{{"numerator":"0","denominator":"1"}}}},"by":{{"amount":{{"numerator":"-3","denominator":"8"}},"unit":"whole-notes"}}}},{{"from":{{"bar":1,"span":2,"fraction":{{"numerator":"2","denominator":"14"}}}},"by":{{"amount":{{"numerator":"-12000","denominator":"1"}},"unit":"frames"}}}}],"divisions":[3,4],"frameRounding":"nearest"}}"#
    );
    let encoded = offset_of(answer_any_encoded(text.as_bytes()));
    let Ok(AnyRequest::Offset(decoded)) = decode_any_request(text.as_bytes()) else {
        panic!("an offset request");
    };
    assert_eq!(answer_offset(&decoded).expect("answered"), encoded);
    let typed = offset_request(vec![
        TypedOffsetItem {
            from: at(1, 1, 0, 1),
            by: by(1, 3, DurationUnit::Spans),
        },
        TypedOffsetItem {
            from: at(2, 1, 0, 1),
            by: by(-3, 8, DurationUnit::WholeNotes),
        },
        TypedOffsetItem {
            from: at(1, 2, 2, 14),
            by: by(-12_000, 1, DurationUnit::Frames),
        },
    ]);
    assert_eq!(answer_offset_typed(&typed).expect("answered"), encoded);
    assert_eq!(encoded.points[0].divisions, [3]);
}

#[test]
fn typed_each_unit_gives_the_same_target_as_its_wire_word() {
    for (unit, amount) in [
        (DurationUnit::Frames, (24_000, 1)),
        (DurationUnit::Seconds, (1, 2)),
        (DurationUnit::WholeNotes, (1, 4)),
        (DurationUnit::Bars, (1, 4)),
        (DurationUnit::Spans, (1, 1)),
    ] {
        let request = TypedOffsetRequest {
            divisions: vec![],
            frame_rounding: FrameRounding::Off,
            ..offset_request(vec![TypedOffsetItem {
                from: at(1, 1, 0, 1),
                by: by(amount.0, amount.1, unit),
            }])
        };
        let result = answer_offset_typed(&request).expect("answered");
        let point = &result.points[0];
        assert_eq!(
            (point.coordinate.bar, point.coordinate.span),
            (1, 2),
            "{unit:?}"
        );
        assert_eq!(point.time.frame, "24000");
        assert_eq!(
            unit,
            DurationUnit::from_name(unit.as_str()).expect("a unit")
        );
    }
}

// ---------------------------------------------------------------------------
// The version gate and the values a typed request can hold
// ---------------------------------------------------------------------------

#[test]
fn typed_the_version_decides_whether_the_operation_exists() {
    let request = |version: &str| TypedLocateRequest {
        version: version.to_owned(),
        ..locate_request(vec![], vec![], FrameRounding::Off)
    };
    // 0.3 is the one version that has `locate`.
    assert!(answer_locate_typed(&request("0.3")).is_ok());
    // 0.2 refuses it as a 0.2 request naming it is refused: allowed-value on
    // `operation`, with the 0.2 wording and the 0.2 version.
    let error = answer_locate_typed(&request("0.2")).expect_err("not in 0.2");
    assert_eq!(error.code, ErrorCode::InvalidField);
    assert_eq!(error.rule.as_deref(), Some("allowed-value"));
    assert_eq!(error.field.as_deref(), Some("operation"));
    assert_eq!(error.version, "0.2");
    assert_eq!(
        error.message,
        "Operation must be one of grid, resolve or reexpress."
    );
    // 0.1 has no operation field at all.
    let error = answer_locate_typed(&request("0.1")).expect_err("not in 0.1");
    assert_eq!(error.rule.as_deref(), Some("unknown-field"));
    assert_eq!(error.field.as_deref(), Some("operation"));
    assert_eq!(error.version, "0.1");
    // A malformed and an unsupported version, found before any identification.
    let error = answer_locate_typed(&request("99")).expect_err("a malformed version");
    assert_eq!(error.rule.as_deref(), Some("version-format"));
    let error = answer_locate_typed(&request("0.9")).expect_err("not supported");
    assert_eq!(error.code, ErrorCode::UnsupportedVersion);
    assert_eq!(
        error.supported_versions.as_deref(),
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
    assert_eq!(error.version, "0.1");
    // The same gate for `offset`.
    let offset = |version: &str| TypedOffsetRequest {
        version: version.to_owned(),
        ..offset_request(vec![])
    };
    assert!(answer_offset_typed(&offset("0.3")).is_ok());
    assert_eq!(
        answer_offset_typed(&offset("0.2"))
            .expect_err("not in 0.2")
            .rule
            .as_deref(),
        Some("allowed-value")
    );
    assert_eq!(
        answer_offset_typed(&offset("0.1"))
            .expect_err("not in 0.1")
            .rule
            .as_deref(),
        Some("unknown-field")
    );
}

#[test]
fn typed_a_decoded_request_built_with_the_wrong_version_is_refused_the_same_way() {
    let text = format!(r#"{{"version":"0.3","operation":"locate",{TA},"times":[]}}"#);
    let Ok(AnyRequest::Locate(mut decoded)) = decode_any_request(text.as_bytes()) else {
        panic!("a locate request");
    };
    assert!(answer_locate(&decoded).is_ok());
    decoded.version = ContractVersion::parse("0.2").expect("0.2");
    let error = answer_locate(&decoded).expect_err("not in 0.2");
    assert_eq!(error.rule.as_deref(), Some("allowed-value"));
    assert_eq!(error.version, "0.2");
}

#[test]
fn typed_extreme_values_are_refused_at_their_own_paths_and_never_wrapped() {
    // A frame beyond the bound: below -(2^127 - 1), the one value of the signed
    // type that is. A frame is signed from 0.6; before it, the sign is the refusal.
    let mut request = locate_request(
        vec![
            TypedTime::Frame {
                frame: 0,
                remainder: None,
            },
            TypedTime::Frame {
                frame: i128::MIN,
                remainder: None,
            },
        ],
        vec![],
        FrameRounding::Off,
    );
    let before = answer_locate_typed(&request).expect_err("a sign before 0.6");
    assert_eq!(before.rule.as_deref(), Some("decimal-text"));
    assert_eq!(before.field.as_deref(), Some("times[1].frame"));
    assert_eq!(before.version, "0.3");
    request.version = "0.6".to_owned();
    let error = answer_locate_typed(&request).expect_err("beyond the bound");
    assert_eq!(error.code, ErrorCode::UnrepresentableValue);
    assert_eq!(error.field.as_deref(), Some("times[1].frame"));
    assert_eq!(error.version, "0.6");
    // The largest unsigned 128-bit value in a remainder's denominator, and the
    // lowest signed one in seconds.
    let request = locate_request(
        vec![TypedTime::Frame {
            frame: 1,
            remainder: Some(fraction(1, u128::MAX)),
        }],
        vec![],
        FrameRounding::Off,
    );
    assert_eq!(
        answer_locate_typed(&request)
            .expect_err("beyond the bound")
            .field
            .as_deref(),
        Some("times[0].remainder.denominator")
    );
    let mut request = locate_request(
        vec![TypedTime::Seconds(signed_fraction(i128::MIN, 1))],
        vec![],
        FrameRounding::Off,
    );
    request.version = "0.6".to_owned();
    assert_eq!(
        answer_locate_typed(&request)
            .expect_err("beyond the bound")
            .field
            .as_deref(),
        Some("times[0].seconds.numerator")
    );
    // A remainder that is not below 1, and a zero denominator.
    let request = locate_request(
        vec![TypedTime::Frame {
            frame: 1,
            remainder: Some(fraction(3, 3)),
        }],
        vec![],
        FrameRounding::Off,
    );
    assert_eq!(
        answer_locate_typed(&request)
            .expect_err("not below 1")
            .rule
            .as_deref(),
        Some("allowed-range")
    );
    let request = locate_request(
        vec![TypedTime::Seconds(signed_fraction(1, 0))],
        vec![],
        FrameRounding::Off,
    );
    assert_eq!(
        answer_locate_typed(&request)
            .expect_err("zero denominator")
            .field
            .as_deref(),
        Some("times[0].seconds.denominator")
    );
}

#[test]
fn typed_a_signed_amount_of_the_extremes_is_refused_and_zero_and_negatives_are_accepted() {
    let item = |amount: TypedSignedFraction| TypedOffsetItem {
        from: at(3, 1, 0, 1),
        by: TypedDuration {
            amount,
            unit: DurationUnit::Frames,
        },
    };
    for numerator in [i128::MIN, i128::MAX, i128::MIN + 1] {
        let request = offset_request(vec![item(TypedSignedFraction {
            numerator,
            denominator: 1,
        })]);
        let result = answer_offset_typed(&request);
        if numerator == i128::MIN {
            // 2^127 in magnitude is beyond the bound: refused at the numerator.
            let error = result.expect_err("beyond the bound");
            assert_eq!(error.code, ErrorCode::UnrepresentableValue);
            assert_eq!(error.field.as_deref(), Some("items[0].by.amount.numerator"));
        } else if numerator == i128::MAX {
            // A target of 2^127 - 1 frames is far above bar 1,010,000.
            let error = result.expect_err("beyond the last bar");
            assert_eq!(error.code, ErrorCode::LimitExceeded);
            assert_eq!(error.field.as_deref(), Some("items[0].by"));
        } else {
            let error = result.expect_err("before the origin");
            assert_eq!(error.rule.as_deref(), Some("before-origin"));
        }
    }
    let request = offset_request(vec![
        item(TypedSignedFraction {
            numerator: 0,
            denominator: 5,
        }),
        item(TypedSignedFraction {
            numerator: -96_000,
            denominator: 1,
        }),
    ]);
    let result = answer_offset_typed(&request).expect("answered");
    assert_eq!(result.points[0].coordinate.bar, 3);
    assert_eq!(result.points[1].coordinate.bar, 2);
    // A zero denominator is refused at its path.
    let request = offset_request(vec![item(TypedSignedFraction {
        numerator: 1,
        denominator: 0,
    })]);
    assert_eq!(
        answer_offset_typed(&request)
            .expect_err("zero denominator")
            .field
            .as_deref(),
        Some("items[0].by.amount.denominator")
    );
}

#[test]
fn typed_counts_coordinates_and_divisions_are_checked_as_on_the_wire() {
    // More than 10,000 entries.
    let times = vec![
        TypedTime::Frame {
            frame: 0,
            remainder: None
        };
        10_001
    ];
    let error = answer_locate_typed(&locate_request(times, vec![], FrameRounding::Off))
        .expect_err("too many");
    assert_eq!(error.code, ErrorCode::LimitExceeded);
    assert_eq!(error.field.as_deref(), Some("times"));
    let items = vec![
        TypedOffsetItem {
            from: at(1, 1, 0, 1),
            by: by(0, 1, DurationUnit::Frames),
        };
        10_001
    ];
    let error = answer_offset_typed(&offset_request(items)).expect_err("too many");
    assert_eq!(error.field.as_deref(), Some("items"));
    // A coordinate beyond the meter and beyond the last bar.
    let error = answer_offset_typed(&offset_request(vec![TypedOffsetItem {
        from: at(1, 5, 0, 1),
        by: by(0, 1, DurationUnit::Frames),
    }]))
    .expect_err("span 5");
    assert_eq!(error.field.as_deref(), Some("items[0].from.span"));
    let error = answer_offset_typed(&offset_request(vec![TypedOffsetItem {
        from: at(1_010_001, 1, 0, 1),
        by: by(0, 1, DurationUnit::Frames),
    }]))
    .expect_err("bar");
    assert_eq!(error.field.as_deref(), Some("items[0].from.bar"));
    // Divisions: 65 entries, and a division of 0.
    let error = answer_locate_typed(&locate_request(vec![], vec![1; 65], FrameRounding::Off))
        .expect_err("too many divisions");
    assert_eq!(error.field.as_deref(), Some("divisions"));
    let error = answer_locate_typed(&locate_request(vec![], vec![0], FrameRounding::Off))
        .expect_err("division zero");
    assert_eq!(error.field.as_deref(), Some("divisions[0]"));
}

#[test]
fn typed_the_grid_typed_entries_stay_grid_only() {
    // Compile-time and run-time: the grid's own typed entry still answers a
    // grid, and its result type is the grid's (not an `Answer`).
    use timetravel_engine::api::{TypedGridRequest, answer_typed};
    let request = TypedGridRequest {
        version: "0.1".to_owned(),
        changes: Vec::new(),
        tempo: tempo(),
        meter: meter(),
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        start_bar: 1,
        bar_count: 1,
        divisions: vec![5, 6],
        frame_rounding: FrameRounding::Off,
    };
    let result = answer_typed(&request).expect("a grid");
    assert_eq!(result.version, "0.1");
}
