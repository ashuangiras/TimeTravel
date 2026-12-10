//! Tests for `EngineApi`: the typed and the decoded entry, one fixed validation
//! order, every rule and limit at and beyond its boundary, the result-size
//! guard, translation and the frame-rounding option (BR1.1 to BR1.8, BR2.5,
//! BR4.6, BR4.9, BR6.1, BR6.2; scenarios S1 to S8, S15 to S17, S20).
//!
//! Two kinds of request enter. A `GridRequest` is the exact-integer form the
//! shared decoder produces (the "decoded" path, called with `answer`). A
//! `TypedGridRequest` is the Rust caller's form, with bounded integers and
//! enumerations (the typed path, called with `answer_typed`). Both are checked
//! by the same code. Written before the behaviour.

use timetravel_contract::{
    ContractError, ContractVersion, ErrorCode, GridRequest, GridResult, Meter, Tempo, WholeNumber,
    decode_request, encode_error, encode_result, limits,
};
use timetravel_engine::api::{
    TypedGridRequest, TypedMeter, TypedTempo, ValidatedRequest, answer, answer_any_encoded,
    answer_encoded, answer_typed, answer_with, map_exact_error,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;
use timetravel_exact::ExactError;

const ONE_BAR: &str = r#"{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}"#;

fn number(value: u64) -> WholeNumber {
    WholeNumber::from(value)
}

/// A typed request, built without the decoder (the typed path of BR5.1).
fn typed(bar_count: u64, divisions: &[u64]) -> GridRequest {
    GridRequest {
        version: ContractVersion::current(),
        changes: Vec::new(),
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
    // Tempo 121 is an ordinary valid tempo from U2 (BR6.1): a result, not
    // not-yet-supported. One beat is 60 x 48,000 / 121 frames.
    let result = answer(&typed_121).expect("121 BPM is a valid request");
    assert_eq!(result.range.end_frame_exclusive, "95207");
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
fn api_invalid_values_that_u1_never_looked_at_are_refused_in_the_fixed_order() {
    // U1 decided support before it looked at any field. From U2 each of these
    // is an ordinary validation error that names its field and rule (BR6.1).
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
        let (code, field, detail) = match name {
            "zero tempo" => (ErrorCode::InvalidField, "tempo.value", "greater-than-zero"),
            "zero sample rate" => (
                ErrorCode::InvalidField,
                "sampleRate",
                "positive-whole-number",
            ),
            "a sample rate beyond every native integer" => {
                (ErrorCode::LimitExceeded, "sampleRate", "sample-rate")
            }
            "zero meter denominator" => (
                ErrorCode::InvalidField,
                "meter.denominator",
                "allowed-value",
            ),
            "empty grouping" => (ErrorCode::InvalidField, "beatGrouping", "grouping-sum"),
            "a start bar beyond every native integer" => {
                (ErrorCode::LimitExceeded, "startBar", "start-bar")
            }
            "a negative bar count" => {
                (ErrorCode::InvalidField, "barCount", "positive-whole-number")
            }
            "a tempo that is not a number" => {
                (ErrorCode::InvalidField, "tempo.value", "tempo-text")
            }
            other => panic!("no expectation for {other}"),
        };
        assert_eq!(error.code, code, "{name}");
        assert_eq!(error.field.as_deref(), Some(field), "{name}");
        let detail_of = error
            .rule
            .as_deref()
            .or_else(|| error.limit.as_ref().map(|limit| limit.name.as_str()));
        assert_eq!(detail_of, Some(detail), "{name}");
    }
}

#[test]
fn api_everything_the_first_slice_refused_is_now_a_result_or_a_validation_error() {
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
        match name {
            "tempo 120. (not digits)" => {
                let error = error_of(&request);
                assert_eq!(error.code, ErrorCode::InvalidField, "{name}");
                assert_eq!(error.field.as_deref(), Some("tempo.value"), "{name}");
                assert_eq!(error.rule.as_deref(), Some("tempo-text"), "{name}");
            }
            "frameRounding floor" | "frameRounding Nearest" => {
                let error = error_of(&request);
                assert_eq!(error.code, ErrorCode::InvalidField, "{name}");
                assert_eq!(error.field.as_deref(), Some("frameRounding"), "{name}");
                assert_eq!(error.rule.as_deref(), Some("allowed-value"), "{name}");
            }
            _ => {
                // Every other request is valid: it is answered, never
                // not-yet-supported (BR6.1).
                let result = ok(&request);
                assert_eq!(result.version, "0.1", "{name}");
                assert!(!result.bars.is_empty(), "{name}");
            }
        }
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
    // Tempo text of any other form is not counted: it is refused as tempo-text,
    // which comes first in the fixed order (BR6.2), before the divisions limit.
    let mut odd_tempo = typed(1, &sixty_five);
    odd_tempo.tempo.value = "1e2".to_owned();
    let error = error_of(&odd_tempo);
    assert_eq!(error.code, ErrorCode::InvalidField);
    assert_eq!(error.rule.as_deref(), Some("tempo-text"));
    // The limits are checked on an otherwise unusual request too.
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
    let outcome = answer_with(&one_bar(), |valid: &ValidatedRequest| {
        let divisions: Vec<u64> = valid.divisions().iter().map(|d| d.get()).collect();
        seen.set(Some((valid.bar_count(), divisions)));
        Err(ExactError::Overflow)
    });
    assert_eq!(outcome, Err(expected));
    assert_eq!(seen.take(), Some((1, vec![5, 6])));
    // A request that fails validation never reaches the engine step.
    let mut invalid = one_bar();
    invalid.tempo.value = "abc".to_owned();
    let outcome = answer_with(&invalid, |_| panic!("the engine step must not run"));
    let error = outcome.expect_err("tempo-text");
    assert_eq!(error.rule.as_deref(), Some("tempo-text"));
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
        r#"{"kind":"error","version":"0.1","requestedVersion":"99.0","code":"unsupported-version","message":"Contract version 99.0 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
    );
    // The version is judged before the limits.
    request.tempo.value = "0000000120".to_owned();
    assert_eq!(error_of(&request).code, ErrorCode::UnsupportedVersion);
}

// ---------------------------------------------------------------------------
// U2 helpers: the typed path, and raw documents for the decoded path
// ---------------------------------------------------------------------------

/// A typed request at the reference settings (120 quarter-note BPM, 4/4 grouped
/// 1+1+1+1, 48 kHz, from bar 1).
fn typed_request(bar_count: u64, divisions: &[u64]) -> TypedGridRequest {
    TypedGridRequest {
        version: "0.1".to_owned(),
        changes: Vec::new(),
        tempo: TypedTempo {
            value: "120".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1; 4],
        sample_rate: 48_000,
        start_bar: 1,
        bar_count,
        divisions: divisions.to_vec(),
        frame_rounding: FrameRounding::Off,
    }
}

fn typed_ok(request: &TypedGridRequest) -> GridResult {
    answer_typed(request).expect("a valid typed request is answered")
}

fn typed_error(request: &TypedGridRequest) -> ContractError {
    answer_typed(request).expect_err("the typed request is refused")
}

const fn note_name(note: CountedNote) -> &'static str {
    match note {
        CountedNote::Whole => "whole",
        CountedNote::Half => "half",
        CountedNote::Quarter => "quarter",
        CountedNote::Eighth => "eighth",
        CountedNote::Sixteenth => "sixteenth",
        CountedNote::ThirtySecond => "thirty-second",
    }
}

fn list(numbers: &[u64]) -> String {
    let items: Vec<String> = numbers.iter().map(ToString::to_string).collect();
    format!("[{}]", items.join(","))
}

/// The wire document a typed request stands for, for the equivalence test.
fn json_of(request: &TypedGridRequest) -> String {
    let rounding = match request.frame_rounding {
        FrameRounding::Off => String::new(),
        FrameRounding::Nearest => r#","frameRounding":"nearest""#.to_owned(),
    };
    format!(
        r#"{{"version":"{}","tempo":{{"value":"{}","note":"{}","dotted":{}}},"meter":{{"numerator":{},"denominator":{}}},"beatGrouping":{},"sampleRate":{},"startBar":{},"barCount":{},"divisions":{}{}}}"#,
        request.version,
        request.tempo.value,
        note_name(request.tempo.note),
        request.tempo.dotted,
        request.meter.numerator,
        request.meter.denominator,
        list(&request.beat_grouping),
        request.sample_rate,
        request.start_bar,
        request.bar_count,
        list(&request.divisions),
        rounding
    )
}

/// A request document written field by field as raw JSON, so a test can supply
/// any value the decoder accepts, including whole numbers beyond every native
/// integer and notes the engine does not know.
#[derive(Clone)]
struct Doc(Vec<(&'static str, String)>);

impl Doc {
    /// The reference one-bar request, `dotted` and `frameRounding` absent.
    fn reference() -> Self {
        Self(vec![
            ("version", r#""0.1""#.to_owned()),
            ("tempo.value", r#""120""#.to_owned()),
            ("tempo.note", r#""quarter""#.to_owned()),
            ("meter.numerator", "4".to_owned()),
            ("meter.denominator", "4".to_owned()),
            ("beatGrouping", "[1,1,1,1]".to_owned()),
            ("sampleRate", "48000".to_owned()),
            ("startBar", "1".to_owned()),
            ("barCount", "1".to_owned()),
            ("divisions", "[5,6]".to_owned()),
        ])
    }

    fn set(mut self, key: &'static str, raw: &str) -> Self {
        match self.0.iter_mut().find(|(name, _)| *name == key) {
            Some(entry) => entry.1 = raw.to_owned(),
            None => self.0.push((key, raw.to_owned())),
        }
        self
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, raw)| raw.as_str())
    }

    fn text(&self) -> String {
        let required = |key: &str| self.get(key).expect("the field is present");
        let dotted = self
            .get("tempo.dotted")
            .map(|raw| format!(r#","dotted":{raw}"#))
            .unwrap_or_default();
        let rounding = self
            .get("frameRounding")
            .map(|raw| format!(r#","frameRounding":{raw}"#))
            .unwrap_or_default();
        format!(
            r#"{{"version":{},"tempo":{{"value":{},"note":{}{}}},"meter":{{"numerator":{},"denominator":{}}},"beatGrouping":{},"sampleRate":{},"startBar":{},"barCount":{},"divisions":{}{}}}"#,
            required("version"),
            required("tempo.value"),
            required("tempo.note"),
            dotted,
            required("meter.numerator"),
            required("meter.denominator"),
            required("beatGrouping"),
            required("sampleRate"),
            required("startBar"),
            required("barCount"),
            required("divisions"),
            rounding
        )
    }

    fn answer(&self) -> Result<GridResult, ContractError> {
        answer_encoded(self.text().as_bytes())
    }

    fn error(&self) -> ContractError {
        self.answer().expect_err("the document is refused")
    }
}

/// The code, the field and the rule (or limit name) of an error.
fn shape(error: &ContractError) -> (&'static str, Option<&str>, Option<&str>) {
    (
        error.code.as_str(),
        error.field.as_deref(),
        error
            .rule
            .as_deref()
            .or_else(|| error.limit.as_ref().map(|limit| limit.name.as_str())),
    )
}

fn expect_shape(error: &ContractError, code: &str, field: Option<&str>, detail: &str) {
    assert_eq!(shape(error), (code, field, Some(detail)), "{error:?}");
}

// ---------------------------------------------------------------------------
// The fixed order, first problem wins (BR1.1, BR6.2)
// ---------------------------------------------------------------------------

/// One bad value per field of the fixed order, with the error it gives alone.
const BAD_FIELDS: [(&str, &str, &str, &str, &str); 10] = [
    (
        "tempo.value",
        r#""abc""#,
        "invalid-field",
        "tempo.value",
        "tempo-text",
    ),
    (
        "tempo.note",
        r#""eigth""#,
        "invalid-field",
        "tempo.note",
        "allowed-value",
    ),
    (
        "meter.numerator",
        "0",
        "invalid-field",
        "meter.numerator",
        "allowed-range",
    ),
    (
        "meter.denominator",
        "3",
        "invalid-field",
        "meter.denominator",
        "allowed-value",
    ),
    (
        "beatGrouping",
        "[0,3]",
        "invalid-field",
        "beatGrouping[0]",
        "positive-whole-number",
    ),
    (
        "sampleRate",
        "0",
        "invalid-field",
        "sampleRate",
        "positive-whole-number",
    ),
    (
        "startBar",
        "0",
        "invalid-field",
        "startBar",
        "positive-whole-number",
    ),
    (
        "barCount",
        "0",
        "invalid-field",
        "barCount",
        "positive-whole-number",
    ),
    (
        "divisions",
        "[5,0]",
        "invalid-field",
        "divisions[1]",
        "positive-whole-number",
    ),
    (
        "frameRounding",
        r#""floor""#,
        "invalid-field",
        "frameRounding",
        "allowed-value",
    ),
];

#[test]
fn api_each_bad_field_alone_gives_its_own_error() {
    for (key, raw, code, field, detail) in BAD_FIELDS {
        let error = Doc::reference().set(key, raw).error();
        expect_shape(&error, code, Some(field), detail);
    }
}

#[test]
fn api_with_two_bad_fields_the_earlier_field_in_the_fixed_order_wins() {
    for (first, later) in
        (0..BAD_FIELDS.len()).flat_map(|i| (i + 1..BAD_FIELDS.len()).map(move |j| (i, j)))
    {
        let (key_a, raw_a, code, field, detail) = BAD_FIELDS[first];
        let (key_b, raw_b, ..) = BAD_FIELDS[later];
        // Set the later field first, to show that the document order is not it.
        let error = Doc::reference().set(key_b, raw_b).set(key_a, raw_a).error();
        expect_shape(&error, code, Some(field), detail);
    }
}

#[test]
fn api_a_bad_tempo_and_a_bad_sample_rate_report_the_tempo() {
    let error = Doc::reference()
        .set("tempo.value", r#""abc""#)
        .set("sampleRate", "0")
        .error();
    expect_shape(&error, "invalid-field", Some("tempo.value"), "tempo-text");
}

#[test]
fn api_the_counted_note_and_rounding_words_are_judged_at_their_own_place_in_the_order() {
    // A bad note beside a bad tempo: the tempo comes first.
    let error = Doc::reference()
        .set("tempo.value", r#""abc""#)
        .set("tempo.note", r#""sixty-fourth""#)
        .error();
    expect_shape(&error, "invalid-field", Some("tempo.value"), "tempo-text");
    // A bad note beside a bad meter: the note comes first (it is not turned
    // into an enumeration before the earlier fields are checked, nor after the
    // later ones).
    let error = Doc::reference()
        .set("tempo.note", r#""sixty-fourth""#)
        .set("meter.numerator", "33")
        .error();
    expect_shape(&error, "invalid-field", Some("tempo.note"), "allowed-value");
    // The words are case-sensitive, and a double dot is not a note.
    for word in [
        r#""Quarter""#,
        r#""quarter ""#,
        r#""""#,
        r#""dotted-quarter""#,
    ] {
        let error = Doc::reference().set("tempo.note", word).error();
        expect_shape(&error, "invalid-field", Some("tempo.note"), "allowed-value");
    }
    // A bad frame rounding is judged last, after every other field.
    let error = Doc::reference()
        .set("frameRounding", r#""floor""#)
        .set("divisions", "[0]")
        .error();
    expect_shape(
        &error,
        "invalid-field",
        Some("divisions[0]"),
        "positive-whole-number",
    );
    for word in [r#""floor""#, r#""Nearest""#, r#""nearest ""#, r#""""#] {
        let error = Doc::reference().set("frameRounding", word).error();
        expect_shape(
            &error,
            "invalid-field",
            Some("frameRounding"),
            "allowed-value",
        );
    }
    assert!(
        Doc::reference()
            .set("frameRounding", r#""nearest""#)
            .answer()
            .is_ok()
    );
}

#[test]
fn api_a_valid_request_with_the_dot_written_false_or_omitted_is_the_same() {
    let omitted = Doc::reference().answer().unwrap();
    assert_eq!(
        Doc::reference()
            .set("tempo.dotted", "false")
            .answer()
            .unwrap(),
        omitted
    );
    let dotted = Doc::reference()
        .set("tempo.dotted", "true")
        .answer()
        .unwrap();
    assert_ne!(dotted, omitted);
}

// ---------------------------------------------------------------------------
// Each rule (S5, S16)
// ---------------------------------------------------------------------------

#[test]
fn api_s16_tempo_text_is_digits_with_an_optional_decimal_point_and_digits() {
    for text in [
        "1e2", "-120", "+120", ".5", "120.", " 120", "120 ", "1 20", "", "abc", "1,5", "0x10", "٣",
    ] {
        let error = Doc::reference()
            .set("tempo.value", &format!("\"{text}\""))
            .error();
        expect_shape(&error, "invalid-field", Some("tempo.value"), "tempo-text");
    }
    for text in ["0", "0.0", "0.000000", "000000"] {
        let error = Doc::reference()
            .set("tempo.value", &format!("\"{text}\""))
            .error();
        expect_shape(
            &error,
            "invalid-field",
            Some("tempo.value"),
            "greater-than-zero",
        );
    }
    // Digits are counted as supplied (BR1.2): 0.0000000 is limit-exceeded
    // (decimal digits) before it is judged zero.
    let error = Doc::reference()
        .set("tempo.value", r#""0.0000000""#)
        .error();
    expect_shape(
        &error,
        "limit-exceeded",
        Some("tempo.value"),
        "tempo-decimal-digits",
    );
    let error = Doc::reference()
        .set("tempo.value", r#""0000000120""#)
        .error();
    expect_shape(
        &error,
        "limit-exceeded",
        Some("tempo.value"),
        "tempo-whole-digits",
    );
    for text in [
        "120",
        "0120",
        "000120",
        "120.0",
        "120.000000",
        "000120.000000",
        "133.3",
        "0.000001",
        "999999.999999",
    ] {
        assert!(
            Doc::reference()
                .set("tempo.value", &format!("\"{text}\""))
                .set("divisions", "[]")
                .answer()
                .is_ok(),
            "{text}"
        );
    }
}

#[test]
fn api_s4_a_decimal_tempo_is_read_exactly() {
    // 133.3 is exactly 1333/10: a bar is 115,200,000/1333 frames, so 1,333 bars
    // are exactly 115,200,000 frames with no rounding.
    let mut request = typed_request(1_333, &[]);
    request.tempo.value = "133.3".to_owned();
    let result = typed_ok(&request);
    assert_eq!(result.range.first_frame, "0");
    assert_eq!(result.range.end_frame_exclusive, "115200000");
    assert_eq!(result.bars[0].end.frame, "86421");
    assert_eq!(result.bars[0].end.remainder.numerator, "807");
    assert_eq!(result.bars[0].end.remainder.denominator, "1333");
}

#[test]
fn api_s5_every_counted_note_with_one_dot() {
    // 60 BPM at 1,000 Hz, 4/4, one bar: a whole note is 4 / value frames' worth.
    // plain: value 1/n of a whole note; dotted: 3/(2n).
    let cases = [
        (CountedNote::Whole, "1000", "667"),
        (CountedNote::Half, "2000", "1334"),
        (CountedNote::Quarter, "4000", "2667"),
        (CountedNote::Eighth, "8000", "5334"),
        (CountedNote::Sixteenth, "16000", "10667"),
        (CountedNote::ThirtySecond, "32000", "21334"),
    ];
    for (note, plain, dotted) in cases {
        for (is_dotted, expected) in [(false, plain), (true, dotted)] {
            let mut request = typed_request(1, &[]);
            request.tempo.value = "60".to_owned();
            request.tempo.note = note;
            request.tempo.dotted = is_dotted;
            request.sample_rate = 1_000;
            let result = typed_ok(&request);
            assert_eq!(
                result.range.end_frame_exclusive, expected,
                "{note:?} dotted {is_dotted}"
            );
        }
    }
    // A note outside whole to thirty-second, or a second dot, is refused (the
    // wire has one boolean for the dot).
    for word in [
        r#""sixty-fourth""#,
        r#""dotted-quarter""#,
        r#""double-dotted""#,
    ] {
        let error = Doc::reference().set("tempo.note", word).error();
        expect_shape(&error, "invalid-field", Some("tempo.note"), "allowed-value");
    }
    let error = Doc::reference().set("tempo.dotted", "2").error();
    assert_eq!(error.code, ErrorCode::InvalidField);
    assert_eq!(error.rule.as_deref(), Some("wrong-type"));
}

#[test]
fn api_the_meter_numerator_and_denominator() {
    for numerator in ["0", "33", "-1", "99999999999999999999999"] {
        let error = Doc::reference()
            .set("meter.numerator", numerator)
            .set("beatGrouping", "[1]")
            .error();
        expect_shape(
            &error,
            "invalid-field",
            Some("meter.numerator"),
            "allowed-range",
        );
    }
    for denominator in [
        "0",
        "3",
        "5",
        "6",
        "7",
        "64",
        "-4",
        "99999999999999999999999",
    ] {
        let error = Doc::reference()
            .set("meter.denominator", denominator)
            .error();
        expect_shape(
            &error,
            "invalid-field",
            Some("meter.denominator"),
            "allowed-value",
        );
    }
    // Meters 1/1 to 32/32 with every allowed denominator are accepted.
    for denominator in [1_u64, 2, 4, 8, 16, 32] {
        for numerator in [1_u64, 3, 7, 32] {
            let mut request = typed_request(1, &[2]);
            request.meter = TypedMeter {
                numerator,
                denominator,
            };
            request.beat_grouping = vec![1; usize::try_from(numerator).unwrap()];
            let result = typed_ok(&request);
            assert_eq!(
                result.bars[0].beat_spans.len(),
                usize::try_from(numerator).unwrap()
            );
        }
    }
}

#[test]
fn api_s16_the_beat_grouping_checks_entries_first_and_then_the_sum() {
    let cases = [
        // (grouping, field, detail)
        ("[1,1,1,2]", "beatGrouping", "grouping-sum"),
        ("[]", "beatGrouping", "grouping-sum"),
        ("[1,1,1]", "beatGrouping", "grouping-sum"),
        ("[5]", "beatGrouping", "grouping-sum"),
        ("[0,3]", "beatGrouping[0]", "positive-whole-number"),
        ("[3,0,1]", "beatGrouping[1]", "positive-whole-number"),
        ("[2,-1,3]", "beatGrouping[1]", "positive-whole-number"),
        // An entry of any size is compared, never added: no overflow anywhere.
        ("[99999999999999999999999]", "beatGrouping", "grouping-sum"),
        (
            "[4,99999999999999999999999]",
            "beatGrouping",
            "grouping-sum",
        ),
        (
            "[18446744073709551615,18446744073709551615]",
            "beatGrouping",
            "grouping-sum",
        ),
        (
            "[1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1]",
            "beatGrouping",
            "grouping-sum",
        ),
        // Every entry is checked before the sum: a later bad entry beats a bad sum.
        ("[5,0]", "beatGrouping[1]", "positive-whole-number"),
    ];
    for (grouping, field, detail) in cases {
        let error = Doc::reference().set("beatGrouping", grouping).error();
        expect_shape(&error, "invalid-field", Some(field), detail);
    }
    for grouping in ["[4]", "[2,2]", "[1,3]", "[3,1]", "[1,1,2]", "[1,1,1,1]"] {
        assert!(
            Doc::reference()
                .set("beatGrouping", grouping)
                .answer()
                .is_ok(),
            "{grouping}"
        );
    }
}

#[test]
fn api_s6_six_eight_grouped_3_3_and_s7_seven_eight_grouped_2_2_3() {
    // S6: 40 dotted-quarter BPM, 6/8 grouped 3+3, 48 kHz, bar 1, division 3.
    let mut request = typed_request(1, &[3]);
    request.tempo.value = "40".to_owned();
    request.tempo.dotted = true;
    request.meter = TypedMeter {
        numerator: 6,
        denominator: 8,
    };
    request.beat_grouping = vec![3, 3];
    let result = typed_ok(&request);
    let frames: Vec<(u64, &str)> = result
        .positions
        .iter()
        .map(|p| (p.coordinate.span, p.time.frame.as_str()))
        .collect();
    assert_eq!(
        frames,
        vec![
            (1, "0"),
            (1, "24000"),
            (1, "48000"),
            (2, "72000"),
            (2, "96000"),
            (2, "120000")
        ]
    );
    assert_eq!(result.range.end_frame_exclusive, "144000");
    let spans: Vec<(&str, &str)> = result.bars[0]
        .beat_spans
        .iter()
        .map(|s| (s.start.frame.as_str(), s.end.frame.as_str()))
        .collect();
    assert_eq!(spans, vec![("0", "72000"), ("72000", "144000")]);

    // S7: 7/8 grouped 2+2+3, 120 quarter-note BPM, 48 kHz, division 30,000.
    let mut request = typed_request(1, &[30_000]);
    request.meter = TypedMeter {
        numerator: 7,
        denominator: 8,
    };
    request.beat_grouping = vec![2, 2, 3];
    let result = typed_ok(&request);
    let spans: Vec<(&str, &str)> = result.bars[0]
        .beat_spans
        .iter()
        .map(|s| (s.start.frame.as_str(), s.end.frame.as_str()))
        .collect();
    assert_eq!(
        spans,
        vec![("0", "24000"), ("24000", "48000"), ("48000", "84000")]
    );
    assert_eq!(result.unavailable_spans.len(), 2);
    for (index, entry) in result.unavailable_spans.iter().enumerate() {
        assert_eq!(entry.division, 30_000);
        assert_eq!(entry.span, u64::try_from(index).unwrap() + 1);
        assert_eq!(entry.reason, "step-shorter-than-one-frame");
        assert_eq!(
            (
                entry.frames_per_step.numerator.as_str(),
                entry.frames_per_step.denominator.as_str()
            ),
            ("4", "5")
        );
    }
    assert_eq!(result.positions.len(), 30_000);
    assert!(result.positions.iter().all(|p| p.coordinate.span == 3));
}

#[test]
fn api_s8_a_division_is_available_when_its_step_is_one_frame_or_more() {
    let result = typed_ok(&typed_request(1, &[24_000, 24_001]));
    assert_eq!(result.positions.len(), 4 * 24_000);
    assert_eq!(result.unavailable_spans.len(), 4);
    for entry in &result.unavailable_spans {
        assert_eq!(entry.division, 24_001);
        assert_eq!(entry.frames_per_step.numerator, "24000");
        assert_eq!(entry.frames_per_step.denominator, "24001");
    }
}

// ---------------------------------------------------------------------------
// Whole numbers, at and beyond each limit (S15)
// ---------------------------------------------------------------------------

#[test]
fn api_s15_each_limit_accepts_the_limit_and_refuses_the_first_value_beyond() {
    // (field key, at the limit, one beyond, the error's field, the limit name, the limit value)
    let sixty_four = list(&[5; 64]);
    let sixty_five = list(&[5; 65]);
    let cases: [(&str, &str, &str, &str, &str, &str); 8] = [
        (
            "sampleRate",
            "1000000",
            "1000001",
            "sampleRate",
            "sample-rate",
            "1000000",
        ),
        (
            "startBar",
            "1000000",
            "1000001",
            "startBar",
            "start-bar",
            "1000000",
        ),
        (
            "barCount",
            "10000",
            "10001",
            "barCount",
            "bar-count",
            "10000",
        ),
        (
            "divisions",
            "[1000000]",
            "[1000001]",
            "divisions[0]",
            "division",
            "1000000",
        ),
        (
            "tempo.value",
            r#""123456""#,
            r#""1234567""#,
            "tempo.value",
            "tempo-whole-digits",
            "6",
        ),
        (
            "tempo.value",
            r#""1.123456""#,
            r#""1.1234567""#,
            "tempo.value",
            "tempo-decimal-digits",
            "6",
        ),
        (
            "divisions",
            &sixty_four,
            &sixty_five,
            "divisions",
            "divisions-per-request",
            "64",
        ),
        (
            "sampleRate",
            "1000000",
            "99999999999999999999999",
            "sampleRate",
            "sample-rate",
            "1000000",
        ),
    ];
    for (key, at, beyond, field, name, value) in cases {
        // Keep the result small: no divisions, except where the field is the divisions.
        let base = if key == "divisions" {
            Doc::reference()
        } else {
            Doc::reference().set("divisions", "[]")
        };
        assert!(base.clone().set(key, at).answer().is_ok(), "{key} at {at}");
        let error = base.set(key, beyond).error();
        expect_shape(&error, "limit-exceeded", Some(field), name);
        let limit = error.limit.as_ref().expect("a limit");
        assert_eq!(
            (limit.name.as_str(), limit.value.as_str()),
            (name, value),
            "{key}"
        );
    }
}

#[test]
fn api_s15_below_one_is_positive_whole_number_and_the_largest_values_are_limits_not_overflows() {
    for key in ["sampleRate", "startBar", "barCount"] {
        for below in ["0", "-1", "-99999999999999999999999"] {
            let error = Doc::reference().set(key, below).error();
            expect_shape(&error, "invalid-field", Some(key), "positive-whole-number");
        }
        for huge in [
            "18446744073709551616",
            "99999999999999999999999999999999999999999999",
        ] {
            let error = Doc::reference().set(key, huge).error();
            assert_eq!(error.code, ErrorCode::LimitExceeded, "{key} {huge}");
            assert_eq!(error.field.as_deref(), Some(key));
        }
    }
    let error = Doc::reference()
        .set("divisions", "[5,99999999999999999999999]")
        .error();
    expect_shape(&error, "limit-exceeded", Some("divisions[1]"), "division");
    let error = Doc::reference().set("divisions", "[-5]").error();
    expect_shape(
        &error,
        "invalid-field",
        Some("divisions[0]"),
        "positive-whole-number",
    );
}

#[test]
fn api_typed_values_are_checked_against_the_same_limits_and_never_narrowed() {
    // 2^32 + 4 would read as 4 if it were narrowed to 32 bits; it must not.
    let wraps = 4_294_967_300_u64;
    let mut request = typed_request(1, &[5, 6]);
    request.meter.numerator = wraps;
    expect_shape(
        &typed_error(&request),
        "invalid-field",
        Some("meter.numerator"),
        "allowed-range",
    );
    let mut request = typed_request(1, &[5, 6]);
    request.meter.denominator = wraps;
    expect_shape(
        &typed_error(&request),
        "invalid-field",
        Some("meter.denominator"),
        "allowed-value",
    );
    let mut request = typed_request(1, &[5, 6]);
    request.beat_grouping = vec![4_294_967_297, 3];
    expect_shape(
        &typed_error(&request),
        "invalid-field",
        Some("beatGrouping"),
        "grouping-sum",
    );
    // Two entries of the largest 64-bit value are compared, never added.
    let mut request = typed_request(1, &[5, 6]);
    request.beat_grouping = vec![u64::MAX, u64::MAX];
    expect_shape(
        &typed_error(&request),
        "invalid-field",
        Some("beatGrouping"),
        "grouping-sum",
    );
    for (name, mutate) in [
        (
            "sampleRate",
            (|r: &mut TypedGridRequest| r.sample_rate = u64::MAX) as fn(&mut TypedGridRequest),
        ),
        ("startBar", |r| r.start_bar = i64::MAX),
        ("barCount", |r| r.bar_count = u64::MAX),
    ] {
        let mut request = typed_request(1, &[5, 6]);
        mutate(&mut request);
        let error = typed_error(&request);
        assert_eq!(error.code, ErrorCode::LimitExceeded, "{name}");
        assert_eq!(error.field.as_deref(), Some(name));
    }
    let request = typed_request(1, &[5, u64::MAX]);
    expect_shape(
        &typed_error(&request),
        "limit-exceeded",
        Some("divisions[1]"),
        "division",
    );
    // Zero is below 1.
    let mut request = typed_request(1, &[5, 6]);
    request.sample_rate = 0;
    expect_shape(
        &typed_error(&request),
        "invalid-field",
        Some("sampleRate"),
        "positive-whole-number",
    );
    let request = typed_request(0, &[5, 6]);
    expect_shape(
        &typed_error(&request),
        "invalid-field",
        Some("barCount"),
        "positive-whole-number",
    );
}

// ---------------------------------------------------------------------------
// Versions on both paths (S17, BR1.8)
// ---------------------------------------------------------------------------

#[test]
fn api_s17_a_malformed_version_is_version_format_and_a_well_formed_one_is_unsupported() {
    let unsupported = r#"{"kind":"error","version":"0.1","requestedVersion":"99.0","code":"unsupported-version","message":"Contract version 99.0 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#;
    let malformed = r#"{"kind":"error","version":"0.1","requestedVersion":"99","code":"invalid-field","field":"version","rule":"version-format","message":"The version must be written as major.minor, such as 0.1."}"#;

    // The typed path (the version is text on a typed request).
    for (version, expected) in [("99.0", unsupported), ("99", malformed)] {
        let mut request = typed_request(1, &[5, 6]);
        request.version = version.to_owned();
        assert_eq!(
            encode_error(&typed_error(&request)),
            expected,
            "typed {version}"
        );
        // The same request as a document, through the decoder.
        let document = json_of(&request);
        assert_eq!(
            encode_error(&answer_encoded(document.as_bytes()).unwrap_err()),
            expected,
            "decoded {version}"
        );
    }
    for version in [
        "v1", "1", "1.", ".1", "1.0.0", "0,1", " 0.1", "0.1 ", "", "1.x",
    ] {
        let mut request = typed_request(1, &[5, 6]);
        request.version = version.to_owned();
        let error = typed_error(&request);
        assert_eq!(
            (
                error.code.as_str(),
                error.field.as_deref(),
                error.rule.as_deref()
            ),
            ("invalid-field", Some("version"), Some("version-format")),
            "{version:?}"
        );
        assert_eq!(error.version, "0.1");
        assert_eq!(error.requested_version.as_deref(), Some(version));
    }
    // Only 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7 and 0.8 are supported; 0.9, 1.0 and the near misses
    // are well formed and refused.
    for version in [
        "0.9", "1.0", "0.10", "00.1", "0.01", "00.2", "0.20", "0.30", "0.50",
    ] {
        let mut request = typed_request(1, &[5, 6]);
        request.version = version.to_owned();
        let error = typed_error(&request);
        assert_eq!(error.code, ErrorCode::UnsupportedVersion, "{version}");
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
    }
}

#[test]
fn api_the_typed_path_checks_the_version_before_every_other_field() {
    let mut request = typed_request(0, &[]);
    request.version = "99.0".to_owned();
    request.tempo.value = "abc".to_owned();
    request.sample_rate = 0;
    assert_eq!(typed_error(&request).code, ErrorCode::UnsupportedVersion);
    request.version = "99".to_owned();
    assert_eq!(
        typed_error(&request).rule.as_deref(),
        Some("version-format")
    );
    request.version = "0.1".to_owned();
    assert_eq!(typed_error(&request).rule.as_deref(), Some("tempo-text"));
}

// ---------------------------------------------------------------------------
// Typed and decoded requests are one path (BR1.7, S20)
// ---------------------------------------------------------------------------

#[test]
fn api_typed_and_decoded_requests_give_identical_results_and_errors() {
    let mut requests: Vec<(&str, TypedGridRequest)> = Vec::new();
    let mut add = |name: &'static str, change: &dyn Fn(&mut TypedGridRequest)| {
        let mut request = typed_request(2, &[2, 3, 4, 5, 6]);
        change(&mut request);
        requests.push((name, request));
    };
    add("the reference request", &|_| {});
    add("nearest", &|r| r.frame_rounding = FrameRounding::Nearest);
    add("a decimal tempo, dotted eighth", &|r| {
        r.tempo.value = "133.3".to_owned();
        r.tempo.note = CountedNote::Eighth;
        r.tempo.dotted = true;
    });
    add("6/8 grouped 3+3", &|r| {
        r.meter = TypedMeter {
            numerator: 6,
            denominator: 8,
        };
        r.beat_grouping = vec![3, 3];
    });
    add("7/8 grouped 2+2+3, a fine division", &|r| {
        r.meter = TypedMeter {
            numerator: 7,
            denominator: 8,
        };
        r.beat_grouping = vec![2, 2, 3];
        r.divisions = vec![30_000, 7];
    });
    add("128 BPM at 44.1 kHz from bar 5", &|r| {
        r.tempo.value = "128".to_owned();
        r.sample_rate = 44_100;
        r.start_bar = 5;
    });
    add("no divisions", &|r| r.divisions = Vec::new());
    add("repeated divisions", &|r| r.divisions = vec![6, 5, 5, 6, 2]);
    add("a zero tempo", &|r| r.tempo.value = "0".to_owned());
    add("a tempo that is not a number", &|r| {
        r.tempo.value = "1e2".to_owned()
    });
    add("seven whole digits", &|r| {
        r.tempo.value = "0000000120".to_owned()
    });
    add("numerator 33", &|r| r.meter.numerator = 33);
    add("denominator 3", &|r| r.meter.denominator = 3);
    add("grouping that does not add up", &|r| {
        r.beat_grouping = vec![1, 1, 1, 2]
    });
    add("a zero grouping entry", &|r| r.beat_grouping = vec![0, 4]);
    add("sample rate 0", &|r| r.sample_rate = 0);
    add("sample rate beyond the limit", &|r| {
        r.sample_rate = 1_000_001
    });
    add("start bar beyond the limit", &|r| r.start_bar = 1_000_001);
    add("bar count beyond the limit", &|r| r.bar_count = 10_001);
    add("a zero division", &|r| r.divisions = vec![5, 0]);
    add("a division beyond the limit", &|r| {
        r.divisions = vec![5, 1_000_001]
    });
    add("65 divisions", &|r| r.divisions = vec![5; 65]);
    add("too many positions", &|r| {
        r.bar_count = 10_000;
        r.divisions = vec![6];
    });
    add("an unsupported version", &|r| r.version = "99.0".to_owned());
    add("a malformed version", &|r| r.version = "99".to_owned());
    for (name, request) in &requests {
        let typed = answer_typed(request);
        let decoded = answer_encoded(json_of(request).as_bytes());
        assert_eq!(typed, decoded, "{name}");
        // The decoded-form entry agrees too.
        if let Ok(wire) = decode_request(json_of(request).as_bytes()) {
            assert_eq!(answer(&wire), typed, "{name}");
        }
    }
    assert!(requests.len() >= 20);
}

#[test]
fn api_s20_the_same_request_twice_gives_the_same_bytes() {
    let request = typed_request(2, &[2, 3, 4, 5, 6]);
    let first = encode_result(&typed_ok(&request));
    assert_eq!(first, encode_result(&typed_ok(&request)));
    assert_eq!(
        first,
        encode_result(&answer_encoded(json_of(&request).as_bytes()).unwrap())
    );
}

// ---------------------------------------------------------------------------
// Ranges through the entry point (S1, S2, S14) and the exact bound
// ---------------------------------------------------------------------------

#[test]
fn api_s1_bars_5_to_8_and_bar_5_alone() {
    let mut request = typed_request(4, &[]);
    request.start_bar = 5;
    let result = typed_ok(&request);
    assert_eq!(result.range.first_frame, "384000");
    assert_eq!(result.range.end_frame_exclusive, "768000");
    assert_eq!(result.range.frame_count, "384000");
    assert_eq!(result.bars.len(), 4);
    assert_eq!(result.bars[0].bar, 5);
    assert_eq!(result.bars[3].end.frame, "768000");
    // S3: bar 5 alone has the positions it has inside bars 5 to 8.
    let mut alone = typed_request(1, &[2]);
    alone.start_bar = 5;
    let mut longer = typed_request(4, &[2]);
    longer.start_bar = 5;
    let (alone, longer) = (typed_ok(&alone), typed_ok(&longer));
    let in_bar_5: Vec<_> = longer
        .positions
        .iter()
        .filter(|p| p.coordinate.bar == 5)
        .cloned()
        .collect();
    assert_eq!(alone.positions, in_bar_5);
}

#[test]
fn api_s2_adjacent_ranges_at_128_bpm_and_44_1_khz_meet_without_gap_or_overlap() {
    let at = |start_bar: i64, bar_count: u64| {
        let mut request = typed_request(bar_count, &[]);
        request.tempo.value = "128".to_owned();
        request.sample_rate = 44_100;
        request.start_bar = start_bar;
        typed_ok(&request).range
    };
    let (one, two, both) = (at(1, 1), at(2, 1), at(1, 2));
    assert_eq!(
        (one.first_frame.as_str(), one.end_frame_exclusive.as_str()),
        ("0", "82688")
    );
    assert_eq!(
        (two.first_frame.as_str(), two.end_frame_exclusive.as_str()),
        ("82688", "165375")
    );
    assert_eq!(
        (both.first_frame.as_str(), both.end_frame_exclusive.as_str()),
        ("0", "165375")
    );
    assert_eq!(one.end_frame_exclusive, two.first_frame);
}

#[test]
fn api_s14_the_largest_request_is_accepted_and_ends_at_bar_1_009_999() {
    let mut request = typed_request(10_000, &[]);
    request.start_bar = 1_000_000;
    let result = typed_ok(&request);
    assert_eq!(result.bars.len(), 10_000);
    assert_eq!(result.bars.first().map(|b| b.bar), Some(1_000_000));
    assert_eq!(result.bars.last().map(|b| b.bar), Some(1_009_999));
    assert!(result.positions.is_empty());
    assert!(result.unavailable_spans.is_empty());
    assert_eq!(result.range.first_frame, (999_999_u64 * 96_000).to_string());
    assert_eq!(
        result.range.end_frame_exclusive,
        (1_009_999_u64 * 96_000).to_string()
    );
    assert_eq!(result.range.frame_count, (10_000_u64 * 96_000).to_string());
}

#[test]
fn api_no_legal_request_reaches_the_exact_bound() {
    // The slowest tempo, the shortest counted note, the fastest sample rate and
    // the largest meter at the largest range: about 6.2 x 10^22 frames.
    let mut request = typed_request(10_000, &[]);
    request.tempo = TypedTempo {
        value: "0.000001".to_owned(),
        note: CountedNote::ThirtySecond,
        dotted: false,
    };
    request.meter = TypedMeter {
        numerator: 32,
        denominator: 1,
    };
    request.beat_grouping = vec![32];
    request.sample_rate = 1_000_000;
    request.start_bar = 1_000_000;
    let result = typed_ok(&request);
    let bar = 32_u128 * 60_000_000 * 1_000_000 * 32;
    assert_eq!(
        result.range.end_frame_exclusive,
        (bar * 1_009_999).to_string()
    );
    assert!(bar * 1_009_999 < 1_u128 << 127);
}

// ---------------------------------------------------------------------------
// The result-size guard through the entry point (BR4.9, S19)
// ---------------------------------------------------------------------------

#[test]
fn api_s19_10_000_bars_of_4_4_division_5_is_accepted_and_division_6_is_refused() {
    let accepted = typed_ok(&typed_request(10_000, &[5]));
    assert_eq!(accepted.positions.len(), 200_000);

    let refused = typed_error(&typed_request(10_000, &[6]));
    assert_eq!(
        encode_error(&refused),
        r#"{"kind":"error","version":"0.1","code":"limit-exceeded","limit":{"name":"positions","value":"200000"},"message":"This request would produce more than 200000 positions.","suggestion":"Use a narrower range, fewer subdivision rows or a coarser division."}"#
    );
    assert_eq!(refused.field, None);
}

#[test]
fn api_s19_a_very_fine_division_is_refused_and_an_unavailable_one_is_not() {
    // 96 kHz makes a beat 48,000 frames: division 30,000 is available and across
    // two bars gives 240,000 positions.
    let mut request = typed_request(2, &[30_000]);
    request.sample_rate = 96_000;
    let error = typed_error(&request);
    expect_shape(&error, "limit-exceeded", None, "positions");
    request.bar_count = 300;
    expect_shape(&typed_error(&request), "limit-exceeded", None, "positions");
    // At 48 kHz the same division is unavailable: a result with no positions.
    let result = typed_ok(&typed_request(2, &[30_000]));
    assert!(result.positions.is_empty());
    assert_eq!(result.unavailable_spans.len(), 4);
    // Division 1 across the largest bar count is 40,000 positions: accepted.
    assert_eq!(
        typed_ok(&typed_request(10_000, &[1])).positions.len(),
        40_000
    );
}

#[test]
fn api_the_size_guard_comes_after_every_field_check_and_the_derived_values() {
    // A request that is both too large and has a bad frame rounding reports the
    // field first (the size is judged only when every field is valid).
    let error = Doc::reference()
        .set("barCount", "10000")
        .set("divisions", "[6]")
        .set("frameRounding", r#""floor""#)
        .error();
    expect_shape(
        &error,
        "invalid-field",
        Some("frameRounding"),
        "allowed-value",
    );
    let error = Doc::reference()
        .set("barCount", "10000")
        .set("divisions", "[6]")
        .error();
    expect_shape(&error, "limit-exceeded", None, "positions");
}

// ---------------------------------------------------------------------------
// U1 compatibility at the entry point, and the retired support check (BR6.1)
// ---------------------------------------------------------------------------

#[test]
fn api_the_two_u1_limit_regressions_still_return_limit_exceeded_on_both_paths() {
    let tempo = Doc::reference().set("tempo.value", r#""0000000120""#);
    expect_shape(
        &tempo.error(),
        "limit-exceeded",
        Some("tempo.value"),
        "tempo-whole-digits",
    );
    let mut request = typed_request(1, &[]);
    request.tempo.value = "0000000120".to_owned();
    expect_shape(
        &typed_error(&request),
        "limit-exceeded",
        Some("tempo.value"),
        "tempo-whole-digits",
    );

    let sixty_five = Doc::reference().set("divisions", &list(&[5, 6].repeat(33)[..65]));
    expect_shape(
        &sixty_five.error(),
        "limit-exceeded",
        Some("divisions"),
        "divisions-per-request",
    );
    let request = typed_request(1, &[5, 6].repeat(33)[..65]);
    expect_shape(
        &typed_error(&request),
        "limit-exceeded",
        Some("divisions"),
        "divisions-per-request",
    );
    // 64 entries that reduce to {5, 6} are the one-bar case.
    let sixty_four = Doc::reference().set("divisions", &list(&[5, 6].repeat(32)));
    assert_eq!(sixty_four.answer(), Doc::reference().answer());
}

#[test]
fn api_not_yet_supported_is_never_returned() {
    // A sample of requests across the whole space: none is not-yet-supported.
    let mut codes = std::collections::BTreeSet::new();
    for tempo in ["20", "120", "121", "133.3", "400", "0.000001", "999999"] {
        for (numerator, denominator, grouping) in [
            (4_u64, 4_u64, vec![1_u64; 4]),
            (7, 8, vec![2, 2, 3]),
            (1, 1, vec![1]),
            (3, 4, vec![3]),
        ] {
            for rate in [44_100_u64, 48_000, 96_000] {
                let mut request = typed_request(2, &[2, 3, 5]);
                request.tempo.value = tempo.to_owned();
                request.meter = TypedMeter {
                    numerator,
                    denominator,
                };
                request.beat_grouping = grouping.clone();
                request.sample_rate = rate;
                codes.insert(match answer_typed(&request) {
                    Ok(_) => "result",
                    Err(error) => error.code.as_str(),
                });
            }
        }
    }
    assert!(!codes.contains("not-yet-supported"), "{codes:?}");
    assert!(codes.contains("result"));
}

// ---------------------------------------------------------------------------
// Messages and the limits table (BR6.3)
// ---------------------------------------------------------------------------

#[test]
fn api_error_messages_are_plain_language_from_the_contract() {
    let cases = [
        (
            Doc::reference().set("tempo.value", r#""abc""#),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"tempo.value","rule":"tempo-text","message":"Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3."}"#,
        ),
        (
            Doc::reference().set("tempo.value", r#""0""#),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"tempo.value","rule":"greater-than-zero","message":"Tempo must be greater than zero."}"#,
        ),
        (
            Doc::reference().set("tempo.note", r#""sixty-fourth""#),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"tempo.note","rule":"allowed-value","message":"Tempo note must be one of whole, half, quarter, eighth, sixteenth or thirty-second."}"#,
        ),
        (
            Doc::reference().set("meter.numerator", "33"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"meter.numerator","rule":"allowed-range","message":"Meter numerator must be from 1 to 32."}"#,
        ),
        (
            Doc::reference().set("meter.denominator", "3"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"meter.denominator","rule":"allowed-value","message":"Meter denominator must be one of 1, 2, 4, 8, 16 or 32."}"#,
        ),
        (
            Doc::reference().set("beatGrouping", "[1,1,1,2]"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"beatGrouping","rule":"grouping-sum","message":"Beat grouping must add up to the meter numerator, 4, with every part 1 or more."}"#,
        ),
        (
            Doc::reference().set("beatGrouping", "[0,3]"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"beatGrouping[0]","rule":"positive-whole-number","message":"Each beat grouping entry must be a whole number of 1 or more."}"#,
        ),
        (
            Doc::reference().set("barCount", "0"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"barCount","rule":"positive-whole-number","message":"Bar count must be a whole number of 1 or more."}"#,
        ),
        (
            Doc::reference().set("divisions", "[5,0]"),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"divisions[1]","rule":"positive-whole-number","message":"Divisions[1] must be a whole number of 1 or more."}"#,
        ),
        (
            Doc::reference().set("frameRounding", r#""floor""#),
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"frameRounding","rule":"allowed-value","message":"Frame rounding must be nearest."}"#,
        ),
        (
            Doc::reference().set("sampleRate", "1000001"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"sampleRate","limit":{"name":"sample-rate","value":"1000000"},"message":"Sample rate is above the limit of 1000000."}"#,
        ),
        (
            Doc::reference().set("startBar", "1000001"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"startBar","limit":{"name":"start-bar","value":"1000000"},"message":"Start bar is above the limit of 1000000."}"#,
        ),
        (
            Doc::reference().set("divisions", "[5,1000001]"),
            r#"{"kind":"error","version":"0.1","code":"limit-exceeded","field":"divisions[1]","limit":{"name":"division","value":"1000000"},"message":"Divisions[1] is above the limit of 1000000."}"#,
        ),
    ];
    for (doc, expected) in cases {
        assert_eq!(encode_error(&doc.error()), expected);
    }
}

/// The limit names and values of the contract summary's limits table.
fn documented_limits() -> Vec<(String, String)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md"
    );
    let text = std::fs::read_to_string(path).expect("the contract summary is readable");
    let table = text
        .split("### Limits, in one place")
        .nth(1)
        .expect("the limits section")
        .split("\n- ")
        .next()
        .expect("the table");
    table
        .lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let name = cells.get(1)?.strip_prefix('`')?.strip_suffix('`')?;
            Some((name.to_owned(), (*cells.get(2)?).to_owned()))
        })
        .collect()
}

#[test]
fn api_every_limit_name_in_the_contracts_limits_table_is_returned_by_a_request() {
    let mut observed: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    let mut note = |error: ContractError| {
        let limit = error.limit.as_ref().expect("a limit error").clone();
        observed.insert(limit.name, limit.value);
    };
    // The semantic limits, through the library.
    note(Doc::reference().set("tempo.value", r#""1234567""#).error());
    note(
        Doc::reference()
            .set("tempo.value", r#""1.1234567""#)
            .error(),
    );
    note(Doc::reference().set("sampleRate", "1000001").error());
    note(Doc::reference().set("startBar", "1000001").error());
    note(Doc::reference().set("barCount", "10001").error());
    note(Doc::reference().set("divisions", "[1000001]").error());
    note(Doc::reference().set("divisions", &list(&[5; 65])).error());
    note(typed_error(&typed_request(10_000, &[6])));
    // The three 0.2 limits, through the dispatcher: a generated 10,001-point
    // request (never stored), a bar one beyond 1,010,000 and nine target rates.
    let timeline = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
    let zero = r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}"#;
    let many = vec![zero; limits::POINTS_PER_REQUEST + 1].join(",");
    let resolve_points = |points: &str| {
        format!(r#"{{"version":"0.2","operation":"resolve",{timeline},"points":[{points}]}}"#)
    };
    note(answer_any_encoded(resolve_points(&many).as_bytes()).unwrap_err());
    note(
        answer_any_encoded(
            resolve_points(
                r#"{"bar":1010001,"span":1,"fraction":{"numerator":"0","denominator":"1"}}"#,
            )
            .as_bytes(),
        )
        .unwrap_err(),
    );
    note(
        answer_any_encoded(
            format!(
                r#"{{"version":"0.2","operation":"reexpress",{timeline},"points":[],"sampleRates":[1,2,3,4,5,6,7,8,9]}}"#
            )
            .as_bytes(),
        )
        .unwrap_err(),
    );
    // The two decoder limits, through the encoded entry.
    let mut oversized = br#"{"version":"0.1"}"#.to_vec();
    oversized.resize(limits::REQUEST_BYTES + 1, b' ');
    note(answer_encoded(&oversized).unwrap_err());
    let deep = format!("{}{}", "[".repeat(65), "]".repeat(65));
    note(answer_encoded(deep.as_bytes()).unwrap_err());
    // The two 0.4 limits, through the dispatcher: seventeen cycle lengths and a
    // `count` of 1,001.
    let cycle = r#"{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"}"#;
    note(
        answer_any_encoded(
            format!(
                r#"{{"version":"0.4","operation":"coincidence",{timeline},"cycleLengths":[{}]}}"#,
                vec![cycle; limits::CYCLES_PER_REQUEST + 1].join(",")
            )
            .as_bytes(),
        )
        .unwrap_err(),
    );
    note(
        answer_any_encoded(
            format!(
                r#"{{"version":"0.4","operation":"coincidence",{timeline},"cycleLengths":[{cycle}],"count":{}}}"#,
                limits::COINCIDENCE_COUNT + 1
            )
            .as_bytes(),
        )
        .unwrap_err(),
    );
    // The exact bound, through the supplied boundary error.
    note(map_exact_error(ExactError::Overflow));

    let documented = documented_limits();
    assert_eq!(
        documented.len(),
        observed.len(),
        "{documented:?} against {observed:?}"
    );
    for (name, value) in &documented {
        let seen = observed
            .get(name)
            .unwrap_or_else(|| panic!("no request returns {name}"));
        if name == "exact-integer-magnitude" {
            assert_eq!(seen, limits::EXACT_INTEGER_MAGNITUDE);
        } else {
            assert_eq!(&value.replace(',', ""), seen, "{name}");
        }
    }
}
