//! Tests for `EngineApi`: the typed and the decoded entry, the two narrow
//! limits, support recognition, translation and the frame-rounding option
//! (BR1.6, BR1.7, BR2.1, BR4.4, BR4.6, BR5.1). Written before the behaviour.

use timetravel_contract::{
    ContractError, ContractVersion, ErrorCode, GridRequest, GridResult, Meter, Tempo, WholeNumber,
    decode_request, encode_error, encode_result,
};
use timetravel_engine::api::{SupportedCase, answer, answer_encoded, answer_with, map_exact_error};
use timetravel_engine::exact::ExactError;

const ONE_BAR: &str = r#"{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}"#;

fn number(value: u64) -> WholeNumber {
    WholeNumber::from(value)
}

/// A typed request, built without the decoder (the typed path of BR5.1).
fn typed(bar_count: u64, divisions: &[u64]) -> GridRequest {
    GridRequest {
        version: ContractVersion::current(),
        tempo: Tempo {
            value: "120".to_owned(),
            note: "quarter".to_owned(),
            dotted: false,
        },
        meter: Meter {
            numerator: number(4),
            denominator: number(4),
        },
        beat_grouping: vec![number(1); 4],
        sample_rate: number(48_000),
        start_bar: number(1),
        bar_count: number(bar_count),
        divisions: divisions.iter().copied().map(number).collect(),
        frame_rounding: None,
    }
}

fn one_bar() -> GridRequest {
    typed(1, &[5, 6])
}

fn two_bars() -> GridRequest {
    typed(2, &[2, 3, 4, 5, 6])
}

fn ok(request: &GridRequest) -> GridResult {
    answer(request).expect("a supported request is answered")
}

fn error_of(request: &GridRequest) -> ContractError {
    answer(request).expect_err("the request is not answered")
}

fn rule(error: &ContractError) -> (&ErrorCode, Option<&str>) {
    (&error.code, error.rule.as_deref())
}

fn first_beat_frames(result: &GridResult) -> Vec<(&str, &[u64])> {
    result
        .positions
        .iter()
        .filter(|p| p.coordinate.bar == 1 && p.coordinate.span == 1)
        .map(|p| (p.time.frame.as_str(), p.divisions.as_slice()))
        .collect()
}

#[test]
fn api_answers_the_one_bar_request_with_the_contracts_numbers() {
    let result = ok(&one_bar());
    assert_eq!(result.version, "0.1");
    assert_eq!(result.range.start_bar, 1);
    assert_eq!(result.range.bar_count, 1);
    assert_eq!(result.range.first_frame, "0");
    assert_eq!(result.range.end_frame_exclusive, "96000");
    assert_eq!(result.range.frame_count, "96000");

    // The ruler: one bar, four one-beat spans of 24,000 frames.
    assert_eq!(result.bars.len(), 1);
    let bar = &result.bars[0];
    assert_eq!(
        (bar.bar, bar.start.frame.as_str(), bar.end.frame.as_str()),
        (1, "0", "96000")
    );
    let spans: Vec<(u64, &str, &str)> = bar
        .beat_spans
        .iter()
        .map(|s| (s.span, s.start.frame.as_str(), s.end.frame.as_str()))
        .collect();
    assert_eq!(
        spans,
        vec![
            (1, "0", "24000"),
            (2, "24000", "48000"),
            (3, "48000", "72000"),
            (4, "72000", "96000")
        ]
    );
    assert_eq!(bar.start.remainder.numerator, "0");
    assert_eq!(bar.start.remainder.denominator, "1");
    assert!(
        bar.start.nearest_frame.is_none(),
        "nearest was not requested"
    );

    // The first nonzero ticks: frame 4,000 (1/6) and frame 4,800 (1/5), 800 apart.
    assert_eq!(result.positions.len(), 40);
    assert_eq!(
        first_beat_frames(&result),
        vec![
            ("0", &[5, 6][..]),
            ("4000", &[6]),
            ("4800", &[5]),
            ("8000", &[6]),
            ("9600", &[5]),
            ("12000", &[6]),
            ("14400", &[5]),
            ("16000", &[6]),
            ("19200", &[5]),
            ("20000", &[6]),
        ]
    );
    let six = &result.positions[1];
    assert_eq!(six.coordinate.fraction.numerator, "1");
    assert_eq!(six.coordinate.fraction.denominator, "6");
    assert_eq!(six.time.remainder.numerator, "0");
    assert_eq!(six.elapsed_seconds.numerator, "1");
    assert_eq!(six.elapsed_seconds.denominator, "12");
    assert_eq!(six.frames, ["4000"]);
    assert_eq!(result.positions[2].elapsed_seconds.denominator, "10");
    assert!(result.unavailable_spans.is_empty());
}

#[test]
fn api_answers_the_two_bar_request_with_shared_positions() {
    let result = ok(&two_bars());
    assert_eq!(result.range.end_frame_exclusive, "192000");
    assert_eq!(result.bars.len(), 2);
    assert_eq!(result.positions.len(), 96);
    let at = |frame: &str| {
        result
            .positions
            .iter()
            .find(|p| p.time.frame == frame)
            .map(|p| p.divisions.clone())
    };
    // The shared half-beat appears once and names 2, 4 and 6.
    assert_eq!(at("12000"), Some(vec![2, 4, 6]));
    assert_eq!(at("8000"), Some(vec![3, 6]));
    assert_eq!(at("16000"), Some(vec![3, 6]));
    assert_eq!(at("6000"), Some(vec![4]));
    assert_eq!(at("18000"), Some(vec![4]));
    assert_eq!(at("24000"), Some(vec![2, 3, 4, 5, 6]));
    assert_eq!(
        at("96000"),
        Some(vec![2, 3, 4, 5, 6]),
        "bar 2 starts a new span"
    );
}

#[test]
fn api_typed_and_decoded_entries_agree_through_one_path() {
    let decoded = decode_request(ONE_BAR.as_bytes()).unwrap();
    assert_eq!(decoded, one_bar());
    let through_text = answer_encoded(ONE_BAR.as_bytes());
    assert_eq!(through_text, answer(&one_bar()));
    assert_eq!(
        encode_result(&through_text.unwrap()),
        encode_result(&ok(&one_bar()))
    );
    // Errors agree too: a decoder error and an engine error.
    assert_eq!(
        answer_encoded(b"").unwrap_err(),
        decode_request(b"").unwrap_err()
    );
    let tempo_121 = ONE_BAR.replace(r#""120""#, r#""121""#);
    let mut typed_121 = one_bar();
    typed_121.tempo.value = "121".to_owned();
    assert_eq!(answer_encoded(tempo_121.as_bytes()), answer(&typed_121));
    assert_eq!(
        rule(&answer(&typed_121).unwrap_err()),
        (&ErrorCode::NotYetSupported, Some("first-slice-subset"))
    );
}

#[test]
fn api_divisions_are_compared_as_a_set_and_the_result_is_the_same() {
    let plain = ok(&one_bar());
    assert_eq!(ok(&typed(1, &[5, 5, 6, 6])), plain);
    assert_eq!(ok(&typed(1, &[6, 5])), plain);
    let sixty_four: Vec<u64> = [5, 6].into_iter().cycle().take(64).collect();
    assert_eq!(
        ok(&typed(1, &sixty_four)),
        plain,
        "64 entries is at the limit"
    );
    assert_eq!(ok(&typed(2, &[6, 5, 4, 3, 2, 2])), ok(&two_bars()));
    // Tempo spellings that read as exactly 120 are the same request.
    for spelling in ["120", "120.0", "0120", "000120.000000", "120.000000"] {
        let mut request = one_bar();
        request.tempo.value = spelling.to_owned();
        assert_eq!(ok(&request), plain, "{spelling}");
    }
}

#[test]
fn api_recognizes_the_two_cases_before_any_timeline_arithmetic() {
    // Each of these would fail or overflow if a timeline were built from it;
    // none is, because support is decided first (BR2.1).
    let cases: Vec<(&str, GridRequest)> = {
        let mut cases = Vec::new();
        let mut zero_tempo = one_bar();
        zero_tempo.tempo.value = "0".to_owned();
        cases.push(("zero tempo", zero_tempo));
        let mut zero_rate = one_bar();
        zero_rate.sample_rate = number(0);
        cases.push(("zero sample rate", zero_rate));
        let mut huge_rate = one_bar();
        huge_rate.sample_rate = WholeNumber::parse("99999999999999999999999").unwrap();
        cases.push(("a sample rate beyond every native integer", huge_rate));
        let mut zero_denominator = one_bar();
        zero_denominator.meter.denominator = number(0);
        cases.push(("zero meter denominator", zero_denominator));
        let mut empty_grouping = one_bar();
        empty_grouping.beat_grouping = Vec::new();
        cases.push(("empty grouping", empty_grouping));
        let mut far_bar = one_bar();
        far_bar.start_bar =
            WholeNumber::parse("99999999999999999999999999999999999999999").unwrap();
        cases.push(("a start bar beyond every native integer", far_bar));
        let mut negative = one_bar();
        negative.bar_count = WholeNumber::parse("-3").unwrap();
        cases.push(("a negative bar count", negative));
        let mut text_tempo = one_bar();
        text_tempo.tempo.value = "abc".to_owned();
        cases.push(("a tempo that is not a number", text_tempo));
        cases
    };
    for (name, request) in cases {
        let error = error_of(&request);
        assert_eq!(
            rule(&error),
            (&ErrorCode::NotYetSupported, Some("first-slice-subset")),
            "{name}"
        );
    }
}

#[test]
fn api_everything_outside_the_two_cases_is_not_yet_supported() {
    let mut cases: Vec<(&str, GridRequest)> = Vec::new();
    let mut add = |name: &'static str, change: &dyn Fn(&mut GridRequest)| {
        let mut request = one_bar();
        change(&mut request);
        cases.push((name, request));
    };
    add("tempo 121", &|r| r.tempo.value = "121".to_owned());
    add("tempo 120.5", &|r| r.tempo.value = "120.5".to_owned());
    add("tempo 120. (not digits)", &|r| {
        r.tempo.value = "120.".to_owned()
    });
    add("a half note", &|r| r.tempo.note = "half".to_owned());
    add("a dotted note", &|r| r.tempo.dotted = true);
    add("3/4", &|r| {
        r.meter.numerator = number(3);
        r.beat_grouping = vec![number(1); 3];
    });
    add("meter 4/8", &|r| r.meter.denominator = number(8));
    add("grouping 2+2", &|r| {
        r.beat_grouping = vec![number(2), number(2)]
    });
    add("44.1 kHz", &|r| r.sample_rate = number(44_100));
    add("start bar 2", &|r| r.start_bar = number(2));
    add("three bars", &|r| r.bar_count = number(3));
    add("two bars with divisions 5 and 6", &|r| {
        r.bar_count = number(2)
    });
    add("one bar with divisions 2 to 6", &|r| {
        r.divisions = [2, 3, 4, 5, 6].map(number).to_vec()
    });
    add("an extra division", &|r| {
        r.divisions = [5, 6, 7].map(number).to_vec()
    });
    add("no divisions", &|r| r.divisions = Vec::new());
    add("only division 5", &|r| r.divisions = vec![number(5)]);
    add("frameRounding floor", &|r| {
        r.frame_rounding = Some("floor".to_owned())
    });
    add("frameRounding Nearest", &|r| {
        r.frame_rounding = Some("Nearest".to_owned())
    });
    add("nearest on an unsupported request", &|r| {
        r.frame_rounding = Some("nearest".to_owned());
        r.tempo.value = "121".to_owned();
    });
    for (name, request) in cases {
        let error = error_of(&request);
        assert_eq!(
            rule(&error),
            (&ErrorCode::NotYetSupported, Some("first-slice-subset")),
            "{name}"
        );
        assert_eq!(
            error.message,
            "This build supports only 120 quarter-note BPM, 4/4 and 48000 Hz from bar 1 with the first-slice division sets."
        );
    }
}

fn limit_text(error: &ContractError) -> String {
    encode_error(error)
}

#[test]
fn api_the_two_narrow_limits_count_what_was_supplied_and_run_in_order() {
    // The regression: 0000000120 reads as exactly 120 but has 7 whole digits.
    let mut seven_digits = one_bar();
    seven_digits.tempo.value = "0000000120".to_owned();
    assert_eq!(
        limit_text(&error_of(&seven_digits)),
        r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"tempo.value","limit":{"name":"tempo-whole-digits","value":"6"},"message":"Tempo has more than 6 digits before the decimal point."}"#
    );
    // Seven decimal digits (and zero): the digit limit comes before anything else.
    let mut decimals = one_bar();
    decimals.tempo.value = "0.0000000".to_owned();
    assert_eq!(
        limit_text(&error_of(&decimals)),
        r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"tempo.value","limit":{"name":"tempo-decimal-digits","value":"6"},"message":"Tempo has more than 6 digits after the decimal point."}"#
    );
    // Whole digits are judged before decimal digits.
    let mut both = one_bar();
    both.tempo.value = "1234567.1234567".to_owned();
    assert_eq!(
        error_of(&both).limit.as_ref().map(|l| l.name.as_str()),
        Some("tempo-whole-digits")
    );
    // At the limit is accepted: 6 whole and 6 decimal digits.
    let mut at_limit = one_bar();
    at_limit.tempo.value = "000120.000000".to_owned();
    assert!(answer(&at_limit).is_ok());

    // The regression: 65 entries that reduce to {5, 6} are counted as supplied.
    let sixty_five: Vec<u64> = [5, 6].into_iter().cycle().take(65).collect();
    assert_eq!(
        limit_text(&error_of(&typed(1, &sixty_five))),
        r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"divisions","limit":{"name":"divisions-per-request","value":"64"},"message":"The request lists more than 64 divisions."}"#
    );
    // The tempo limit is checked before the divisions limit.
    let mut both_limits = typed(1, &sixty_five);
    both_limits.tempo.value = "0000000120".to_owned();
    assert_eq!(
        error_of(&both_limits)
            .limit
            .as_ref()
            .map(|l| l.name.as_str()),
        Some("tempo-whole-digits")
    );
    // Tempo text of any other form is not counted, so the divisions limit is next.
    let mut odd_tempo = typed(1, &sixty_five);
    odd_tempo.tempo.value = "1e2".to_owned();
    assert_eq!(
        error_of(&odd_tempo).limit.as_ref().map(|l| l.name.as_str()),
        Some("divisions-per-request")
    );
    // The limits come before support: an unsupported request still hits them.
    let mut unsupported = typed(3, &sixty_five);
    unsupported.start_bar = number(7);
    assert_eq!(error_of(&unsupported).code, ErrorCode::LimitExceeded);
}

#[test]
fn api_frame_rounding_nearest_adds_nearest_frame_everywhere_and_changes_nothing_else() {
    for plain_request in [one_bar(), two_bars()] {
        let mut rounded_request = plain_request.clone();
        rounded_request.frame_rounding = Some("nearest".to_owned());
        let plain = ok(&plain_request);
        let rounded = ok(&rounded_request);

        // Every position carries its frame as the nearest frame (U1 ticks are on frames).
        for position in &rounded.positions {
            assert_eq!(
                position.nearest_frame.as_deref(),
                Some(position.time.frame.as_str())
            );
        }
        // And every bar and beat-span boundary point does.
        for bar in &rounded.bars {
            for point in [&bar.start, &bar.end] {
                assert_eq!(point.nearest_frame.as_deref(), Some(point.frame.as_str()));
            }
            for span in &bar.beat_spans {
                for point in [&span.start, &span.end] {
                    assert_eq!(point.nearest_frame.as_deref(), Some(point.frame.as_str()));
                }
            }
        }
        // Without the option the field is absent everywhere.
        assert!(plain.positions.iter().all(|p| p.nearest_frame.is_none()));
        assert!(plain.bars.iter().all(|b| {
            b.start.nearest_frame.is_none()
                && b.end.nearest_frame.is_none()
                && b.beat_spans
                    .iter()
                    .all(|s| s.start.nearest_frame.is_none() && s.end.nearest_frame.is_none())
        }));

        // Stripping nearestFrame from the rounded result gives the plain result.
        let mut stripped = rounded.clone();
        for position in &mut stripped.positions {
            position.nearest_frame = None;
        }
        for bar in &mut stripped.bars {
            bar.start.nearest_frame = None;
            bar.end.nearest_frame = None;
            for span in &mut bar.beat_spans {
                span.start.nearest_frame = None;
                span.end.nearest_frame = None;
            }
        }
        assert_eq!(stripped, plain);
    }
}

#[test]
fn api_a_supplied_boundary_error_is_mapped_to_unrepresentable_value() {
    let expected = ContractError::unrepresentable_value();
    assert_eq!(map_exact_error(ExactError::Overflow), expected);
    // The seam: the engine step reports a boundary error and EngineApi maps it.
    let seen = std::cell::Cell::new(None);
    let outcome = answer_with(&one_bar(), |case: &SupportedCase| {
        seen.set(Some((case.bar_count(), case.divisions().to_vec())));
        Err(ExactError::Overflow)
    });
    assert_eq!(outcome, Err(expected));
    assert_eq!(seen.take(), Some((1, vec![5, 6])));
    // A request that is not supported never reaches the engine step.
    let mut unsupported = one_bar();
    unsupported.tempo.value = "121".to_owned();
    let outcome = answer_with(&unsupported, |_| panic!("the engine step must not run"));
    assert_eq!(outcome, Err(ContractError::not_yet_supported()));
    // Other arithmetic failures cannot come from a request; they are internal failures.
    for other in [ExactError::DivisionByZero, ExactError::Negative] {
        assert_eq!(map_exact_error(other), ContractError::engine_failure());
    }
    let envelope = encode_error(&map_exact_error(ExactError::Overflow));
    assert!(envelope.contains(r#""code":"unrepresentable-value""#));
    assert!(envelope.contains(r#""name":"exact-integer-magnitude""#));
}

#[test]
fn api_the_typed_path_checks_the_version_against_the_supported_set() {
    let mut request = one_bar();
    request.version = ContractVersion::parse("99.0").unwrap();
    assert_eq!(
        encode_error(&error_of(&request)),
        r#"{"kind":"error","version":"0.1","requestedVersion":"99.0","code":"unsupported-version","message":"Contract version 99.0 is not supported. Supported versions: 0.1.","supportedVersions":["0.1"]}"#
    );
    // The version is judged before the limits.
    request.tempo.value = "0000000120".to_owned();
    assert_eq!(error_of(&request).code, ErrorCode::UnsupportedVersion);
}
