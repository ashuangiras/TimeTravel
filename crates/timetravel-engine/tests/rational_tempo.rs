//! Contract 0.5, exact rational tempo: `p/q` inside `tempo.value`.
//!
//! Written before the behaviour (the red state): on the 0.4 tree `0.5` is an
//! unsupported version, so every success case here fails at run time. Each case
//! runs on the decoded path (`answer_any_encoded`, the entry the program and the
//! bridge call) and on the typed path (`answer_typed`), which must agree text
//! for text, because both end in the same `validate_timeline`.
//!
//! The grammar, limits, check order and messages are those of the approved
//! contract (contract-summary, sections 3 to 5): a text with no slash is judged
//! by the unchanged decimal grammar in every version; a text with a slash is a
//! ratio only in a request that names `0.5`.

use std::fs;
use std::path::{Path, PathBuf};

use timetravel_contract::fixtures::parse_operation_example;
use timetravel_contract::{Answer, encode_answer_outcome};
use timetravel_engine::api::{
    TypedGridRequest, TypedMeter, TypedTempo, answer_any_encoded, answer_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

// ---- the requests -------------------------------------------------------------------------

/// A grid request: 4/4 at 48 kHz, two bars, division 7, with the version, the
/// tempo text and the rest of the tempo object as given.
fn grid_text(version: &str, tempo_value: &str) -> String {
    format!(
        r#"{{"version":"{version}","tempo":{{"value":"{tempo_value}","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":2,"divisions":[7]}}"#
    )
}

fn decoded(text: &str) -> String {
    encode_answer_outcome(&answer_any_encoded(text.as_bytes()))
}

fn typed_request(version: &str, tempo_value: &str) -> TypedGridRequest {
    TypedGridRequest {
        version: version.to_owned(),
        changes: Vec::new(),
        tempo: TypedTempo {
            value: tempo_value.to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        start_bar: 1,
        bar_count: 2,
        divisions: vec![7],
        frame_rounding: FrameRounding::Off,
    }
}

fn typed(version: &str, tempo_value: &str) -> String {
    encode_answer_outcome(&answer_typed(&typed_request(version, tempo_value)).map(Answer::Grid))
}

/// The answer on both paths, which must be the same text.
fn answer(version: &str, tempo_value: &str) -> String {
    let wire = decoded(&grid_text(version, tempo_value));
    assert_eq!(
        typed(version, tempo_value),
        wire,
        "the typed and the decoded path differ for {tempo_value:?} at {version}"
    );
    wire
}

/// The answer on both paths, which must be a grid result (so that two equal
/// answers cannot be two equal refusals).
fn answer_ok(version: &str, tempo_value: &str) -> String {
    let text = answer(version, tempo_value);
    assert!(
        text.starts_with(&format!(r#"{{"kind":"grid-result","version":"{version}""#)),
        "{tempo_value:?} at {version} gives a grid result: {text}"
    );
    text
}

// ---- the errors, as text --------------------------------------------------------------------

const TEMPO_TEXT_MESSAGE: &str = "Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3.";

fn rule_error(version: &str, rule: &str, message: &str) -> String {
    format!(
        r#"{{"kind":"error","version":"{version}","code":"invalid-field","field":"tempo.value","rule":"{rule}","message":"{message}"}}"#
    )
}

fn limit_error(version: &str, name: &str, value: &str, message: &str) -> String {
    format!(
        r#"{{"kind":"error","version":"{version}","code":"limit-exceeded","field":"tempo.value","limit":{{"name":"{name}","value":"{value}"}},"message":"{message}"}}"#
    )
}

fn ratio_text_error() -> String {
    rule_error(
        "0.5",
        "tempo-ratio-text",
        "A ratio tempo must be written as two whole numbers separated by one slash, such as 400/3: digits only, with no sign, space or decimal point.",
    )
}

fn numerator_error() -> String {
    limit_error(
        "0.5",
        "tempo-numerator-digits",
        "12",
        "Tempo ratio has more than 12 digits before the slash.",
    )
}

fn denominator_digits_error() -> String {
    limit_error(
        "0.5",
        "tempo-denominator-digits",
        "7",
        "Tempo ratio has more than 7 digits after the slash.",
    )
}

fn denominator_zero_error() -> String {
    rule_error(
        "0.5",
        "tempo-ratio-denominator",
        "Tempo ratio denominator must be greater than zero.",
    )
}

fn greater_than_zero_error(version: &str) -> String {
    rule_error(
        version,
        "greater-than-zero",
        "Tempo must be greater than zero.",
    )
}

// ---- exact values ------------------------------------------------------------------------------

#[test]
fn rational_tempo_400_3_is_exactly_21600_frames_a_quarter_note_at_0_5() {
    let text = answer_ok("0.5", "400/3");
    // A quarter note lasts 60 * 3 / 400 = 0.45 s: 21,600 frames at 48 kHz, so a
    // 4/4 bar is exactly 86,400 frames and bar 2 starts on a whole frame.
    assert!(
        text.contains(r#""frame":"86400","remainder":{"numerator":"0","denominator":"1"}"#),
        "bar 2 starts exactly at frame 86,400: {text}"
    );
    // One seventh of the first quarter note: 21,600 / 7 = 3,085 and 5/7 frames,
    // and 9/140 of a second.
    assert!(
        text.contains(r#""frame":"3085","remainder":{"numerator":"5","denominator":"7"}"#),
        "one seventh of a quarter note is frame 3,085 and 5/7: {text}"
    );
    assert!(
        text.contains(r#""elapsedSeconds":{"numerator":"9","denominator":"140"}"#),
        "one seventh of a quarter note is 9/140 s: {text}"
    );
}

#[test]
fn rational_tempo_unreduced_and_leading_zero_spellings_read_as_the_same_tempo() {
    let exact = answer_ok("0.5", "400/3");
    for spelling in ["800/6", "0400/3", "400/0003", "00000400/0000003"] {
        assert_eq!(answer_ok("0.5", spelling), exact, "{spelling} is 400/3");
    }
    // A ratio over one is the whole-number tempo, in the same answer.
    assert_eq!(answer_ok("0.5", "120/1"), answer_ok("0.5", "120"));
    assert_eq!(answer_ok("0.5", "240/2"), answer_ok("0.5", "120"));
}

#[test]
fn rational_tempo_the_decimal_extremes_written_as_ratios_equal_their_decimals() {
    for (ratio, decimal) in [
        ("1/1000000", "0.000001"),
        ("999999999999/1000000", "999999.999999"),
        ("1333/10", "133.3"),
    ] {
        assert_eq!(
            answer_ok("0.5", ratio),
            answer_ok("0.5", decimal),
            "{ratio}"
        );
    }
}

#[test]
fn rational_tempo_the_nearest_decimal_is_not_the_exact_ratio() {
    // 133.333333 is 133333333/1000000, not 400/3: the bar starts differ, which a
    // finite decimal cannot avoid.
    assert_ne!(answer_ok("0.5", "133.333333"), answer_ok("0.5", "400/3"));
}

// ---- the grammar and its errors, in the order of the contract --------------------------------

#[test]
fn rational_tempo_a_ratio_with_a_bad_shape_is_tempo_ratio_text() {
    for text in [
        "-400/3",
        "+400/3",
        "400/-3",
        "1.5/3",
        "400/1.5",
        "400/3/2",
        "/3",
        "400/",
        "/",
        "4 00/3",
        " 400/3",
        "400/3 ",
        "400 /3",
        "400/ 3",
        "1e3/3",
        "400/3e0",
        "０４００/3",
        "4٠٠/3",
    ] {
        assert_eq!(answer("0.5", text), ratio_text_error(), "{text:?}");
    }
}

#[test]
fn rational_tempo_the_digit_limits_count_the_text_as_written() {
    // 12 digits before the slash and 7 after are allowed, leading zeros included.
    for text in [
        "999999999999/1",
        "000000000001/9999999",
        "1/0000001",
        "1/9999999",
    ] {
        let result = answer("0.5", text);
        assert!(
            result.starts_with(r#"{"kind":"grid-result""#),
            "{text}: {result}"
        );
    }
    for text in ["1234567890123/7", "0000000000001/7", "1234567890123/0"] {
        assert_eq!(answer("0.5", text), numerator_error(), "{text}");
    }
    for text in ["400/12345678", "400/00000001", "0/12345678"] {
        assert_eq!(answer("0.5", text), denominator_digits_error(), "{text}");
    }
    // Both limits are exceeded: the numerator is judged first.
    assert_eq!(answer("0.5", "1234567890123/12345678"), numerator_error());
}

#[test]
fn rational_tempo_a_zero_denominator_is_refused_before_a_zero_numerator() {
    assert_eq!(answer("0.5", "400/0"), denominator_zero_error());
    assert_eq!(answer("0.5", "0/0"), denominator_zero_error());
    assert_eq!(answer("0.5", "400/0000000"), denominator_zero_error());
    assert_eq!(answer("0.5", "0/3"), greater_than_zero_error("0.5"));
    assert_eq!(answer("0.5", "0000/1"), greater_than_zero_error("0.5"));
}

#[test]
fn rational_tempo_a_text_without_a_slash_keeps_the_decimal_rules_and_messages_at_0_5() {
    let decimal_errors = [
        ("abc", rule_error("0.5", "tempo-text", TEMPO_TEXT_MESSAGE)),
        ("120.", rule_error("0.5", "tempo-text", TEMPO_TEXT_MESSAGE)),
        (".5", rule_error("0.5", "tempo-text", TEMPO_TEXT_MESSAGE)),
        ("-120", rule_error("0.5", "tempo-text", TEMPO_TEXT_MESSAGE)),
        ("", rule_error("0.5", "tempo-text", TEMPO_TEXT_MESSAGE)),
        (
            "0000000120",
            limit_error(
                "0.5",
                "tempo-whole-digits",
                "6",
                "Tempo has more than 6 digits before the decimal point.",
            ),
        ),
        (
            "0.0000000",
            limit_error(
                "0.5",
                "tempo-decimal-digits",
                "6",
                "Tempo has more than 6 digits after the decimal point.",
            ),
        ),
        ("0", greater_than_zero_error("0.5")),
        ("0.000000", greater_than_zero_error("0.5")),
    ];
    for (text, expected) in decimal_errors {
        assert_eq!(answer("0.5", text), expected, "{text:?}");
    }
    // The decimal text that is accepted is accepted as before.
    for text in ["120", "133.3", "0120", "999999.999999", "0.000001"] {
        let result = answer("0.5", text);
        assert!(
            result.starts_with(r#"{"kind":"grid-result""#),
            "{text}: {result}"
        );
    }
}

#[test]
fn rational_tempo_the_tempo_is_still_checked_first_among_the_timeline_fields() {
    let bad_note = r#"{"version":"0.5","tempo":{"value":"400/","note":"bogus"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":2,"divisions":[7]}"#;
    assert_eq!(decoded(bad_note), ratio_text_error());
    let bad_meter = r#"{"version":"0.5","tempo":{"value":"400/0","note":"quarter"},"meter":{"numerator":99,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":2,"divisions":[7]}"#;
    assert_eq!(decoded(bad_meter), denominator_zero_error());
}

// ---- the version gate, for both paths -------------------------------------------------------------

#[test]
fn rational_tempo_a_slash_text_at_0_1_to_0_4_is_the_old_tempo_text_error_with_the_requests_version()
{
    for version in ["0.1", "0.2", "0.3", "0.4"] {
        for text in ["400/3", "1/1000000", "120/1"] {
            assert_eq!(
                answer(version, text),
                rule_error(version, "tempo-text", TEMPO_TEXT_MESSAGE),
                "{text} at {version}"
            );
        }
    }
}

#[test]
fn rational_tempo_the_same_decimal_request_answers_alike_in_every_version() {
    // The decimal path is not touched: the answer at 0.5 is the answer at 0.4
    // with only the version changed.
    let at_0_4 = answer_ok("0.4", "133.3");
    let at_0_5 = answer_ok("0.5", "133.3");
    assert_eq!(
        at_0_5,
        at_0_4.replacen(r#""version":"0.4""#, r#""version":"0.5""#, 1)
    );
}

// ---- the nine other operations ---------------------------------------------------------------------

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The request of one committed operation example, with the version and the tempo
/// text replaced.
fn operation_request(file: &str, version: &str, tempo_value: &str) -> String {
    let path = workspace_root().join("fixtures").join(file);
    let text =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let example =
        parse_operation_example(&text).unwrap_or_else(|error| panic!("{file}: {error:?}"));
    let request = example.request;
    let start = request
        .find(r#""version":""#)
        .unwrap_or_else(|| panic!("{file}: no version"))
        + r#""version":""#.len();
    let end = start + request[start..].find('"').expect("a closing quote");
    let request = format!("{}{version}{}", &request[..start], &request[end..]);
    let marker = r#""tempo":{"value":""#;
    let start = request
        .find(marker)
        .unwrap_or_else(|| panic!("{file}: no tempo"))
        + marker.len();
    let end = start + request[start..].find('"').expect("a closing quote");
    format!("{}{tempo_value}{}", &request[..start], &request[end..])
}

const OPERATION_EXAMPLES: [(&str, &str); 9] = [
    ("resolve", "resolve/resolve-one-seventh-matches-grid.json"),
    (
        "reexpress",
        "reexpress/reexpress-one-seventh-at-three-rates.json",
    ),
    ("locate", "locate/locate-origin-and-first-frames.json"),
    ("offset", "offset/offset-dotted-eighth-over-a-beat.json"),
    ("window", "window/window-one-bar-divisions-5-6.json"),
    ("count", "count/count-covering-bar-1-by-time.json"),
    ("phase", "phase/phase-three-beat-cycle-in-4-4.json"),
    ("unphase", "unphase/unphase-negative-cycle.json"),
    ("coincidence", "coincidence/coincidence-from-an-anchor.json"),
];

#[test]
fn rational_tempo_every_other_operation_reads_a_ratio_at_0_5_and_refuses_it_at_0_4() {
    for (operation, file) in OPERATION_EXAMPLES {
        let at_0_5 = decoded(&operation_request(file, "0.5", "400/3"));
        assert!(
            at_0_5.starts_with(&format!(r#"{{"kind":"{operation}-result","version":"0.5""#)),
            "{operation} at 0.5: {at_0_5}"
        );
        let at_0_4 = decoded(&operation_request(file, "0.4", "400/3"));
        assert_eq!(
            at_0_4,
            rule_error("0.4", "tempo-text", TEMPO_TEXT_MESSAGE),
            "{operation} at 0.4"
        );
        // An unreduced spelling is the same tempo in every operation.
        assert_eq!(
            decoded(&operation_request(file, "0.5", "800/6")),
            at_0_5,
            "{operation}: 800/6"
        );
    }
}
